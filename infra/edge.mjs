// Local TLS ingress. Only expose the HTTP app and the authenticated Pusher protocol.
import https from "node:https";
import http from "node:http";
import { readFileSync } from "node:fs";
import { WebSocket, WebSocketServer } from "ws";
const tls = {
  key: readFileSync(".local/tls.key"),
  cert: readFileSync(".local/tls.pem"),
};
function forward(req, res, port, authority) {
  const headers = {
    ...req.headers,
    host: authority,
    "x-forwarded-host": authority,
    "x-forwarded-for": req.socket.remoteAddress,
    "x-forwarded-proto": "https",
    "x-forwarded-port": authority.split(":")[1],
  };
  delete headers.forwarded;
  const target = http.request(
    { hostname: "127.0.0.1", port, path: req.url, method: req.method, headers },
    (up) => {
      const extra =
        port === 19401
          ? {
              "cache-control": "no-store",
              "referrer-policy": "no-referrer",
              "x-content-type-options": "nosniff",
              "content-security-policy":
                "default-src 'self'; connect-src 'self' wss://localhost:19443; img-src 'self' data:; style-src 'self'; frame-ancestors 'none'; base-uri 'none'",
            }
          : {};
      res.writeHead(up.statusCode, { ...up.headers, ...extra });
      up.pipe(res);
    },
  );
  target.on("error", () => {
    if (!res.headersSent) res.writeHead(502);
    res.end("Service unavailable");
  });
  req.pipe(target);
}
https
  .createServer(tls, (req, res) => forward(req, res, 19490, "127.0.0.1:19444"))
  .listen(19444, "127.0.0.1");
const server = https.createServer(tls, (req, res) => {
  if (
    req.headers.host !== "localhost:19443" ||
    !req.url.startsWith("/") ||
    req.url.startsWith("//")
  )
    return res.writeHead(400).end();
  forward(req, res, 19401, "localhost:19443");
});
const wss = new WebSocketServer({ noServer: true, maxPayload: 8192 });
server.on("upgrade", async (req, socket, head) => {
  const reject = () =>
    socket.end("HTTP/1.1 403 Forbidden\r\nConnection: close\r\n\r\n");
  if (
    req.headers.origin !== process.env.APP_URL ||
    req.headers.host !== "localhost:19443" ||
    !req.url.startsWith("/app/" + process.env.REVERB_APP_KEY + "?")
  )
    return reject();
  let handle;
  try {
    const reply = await fetch("http://127.0.0.1:19401/live", {
      headers: { cookie: req.headers.cookie || "", accept: "application/json" },
      signal: AbortSignal.timeout(1500),
    });
    if (!reply.ok) return reject();
    handle = (await reply.json()).handle;
    if (!handle) return reject();
  } catch {
    return reject();
  }
  if (socket.destroyed) return;
  wss.handleUpgrade(req, socket, head, (client) => {
    const upstream = new WebSocket("ws://127.0.0.1:19402" + req.url, {
      origin: process.env.APP_URL,
    });
    const channel = "presence-session." + handle;
    let stopped = false,
      checking = false;
    const close = () => {
      if (stopped) return;
      stopped = true;
      clearInterval(timer);
      client.terminate();
      upstream.terminate();
    };
    const valid = async () => {
      try {
        const r = await fetch("http://127.0.0.1:19401/api/live-check", {
          headers: {
            "x-live": handle,
            "x-ingress": process.env.INGRESS_SECRET,
          },
          signal: AbortSignal.timeout(450),
        });
        await r.arrayBuffer();
        return r.ok;
      } catch {
        return false;
      }
    };
    const timer = setInterval(async () => {
      if (checking) return;
      checking = true;
      if (!(await valid())) close();
      checking = false;
    }, 400);
    for (const s of [upstream, client]) {
      s.on("close", close);
      s.on("error", close);
    }
    client.on("message", (raw) => {
      try {
        const msg = JSON.parse(raw);
        if (
          ![
            "pusher:ping",
            "pusher:pong",
            "pusher:subscribe",
            "pusher:unsubscribe",
          ].includes(msg.event)
        )
          return close();
        if (msg.event.includes("subscribe") && msg.data?.channel !== channel)
          return close();
        if (upstream.readyState === 1) upstream.send(raw.toString());
      } catch {
        close();
      }
    });
    upstream.on("message", async (raw) => {
      if (!(await valid())) return close();
      if (client.readyState === 1) client.send(raw.toString());
    });
  });
});
server.listen(19443, "127.0.0.1");

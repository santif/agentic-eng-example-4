import Echo from "laravel-echo";
import Pusher from "pusher-js";
import morphdom from "morphdom";

const one = (selector, root = document) => root.querySelector(selector);
const all = (selector, root = document) => [...root.querySelectorAll(selector)];
const { handle, key, role } = document.body.dataset;
const csrf = one('meta[name="csrf-token"]').content;
const sync = one("#sync");
let busy = false,
  queued = false,
  connected = false,
  timer,
  last = 0,
  stale = false;
let offset = Number(one("#main").dataset.now) - Date.now();
const messages = {
  too_light: "That pack is below 90%. Try a heavier one or omit the item.",
  too_many: "The count is above the requested quantity.",
  stale_task: "This task changed. Check the current assignment and try again.",
  unfinished: "Complete each line before finishing.",
  not_assigned: "Another picker has this order.",
  offer_changed: "This offer changed. Check the latest price before saving.",
  basket_changed:
    "Your basket changed in another tab. Check the new quantities.",
  terms_changed: "An offer changed. Review the new prices.",
  already_resolved: "This request has already been resolved.",
  invalid_input:
    "Check the amount. Quantities must be whole numbers and prices can have two decimal places.",
  unavailable: "That offer is no longer available. Remove it from your basket.",
  unit_changed: "The unit changed. Remove this item and add it again.",
  invalid_offer: "Enter a name and a price above zero.",
  invalid_key: "Refresh this page before trying again.",
  invalid_body: "Check your entry and try again.",
  forbidden: "This action is unavailable in your workspace.",
  not_found: "This order is no longer available.",
  key_reused: "The original request changed. Check the latest result.",
  empty_basket: "Add an item before placing an order.",
  unknown_proposal: "This weight request is no longer available.",
  already_claimed: "Another picker has claimed this order.",
  missing_line: "That item is no longer on this order.",
  line_settled: "This item has already been packed or omitted.",
  waiting: "Wait for a response before changing this item.",
  wrong_pack: "Only the approved pack can be recorded.",
  reason_required: "Choose a reason to omit this item.",
  invalid_quantity: "Enter a whole quantity.",
  not_waiting: "There is no open request to withdraw.",
};
function notice(message) {
  const el = one("#notice");
  el.textContent = message;
  el.hidden = false;
  clearTimeout(timer);
  timer = setTimeout(() => {
    el.hidden = true;
  }, 5200);
}
function filter() {
  const query = one("#search")?.value.toLowerCase().trim() || "";
  const cards = all("[data-name]");
  for (const card of cards)
    card.hidden = !card.dataset.name.toLowerCase().includes(query);
  const empty = one("#empty-search");
  if (empty) empty.hidden = cards.some((c) => !c.hidden);
}
function connection() {
  sync.classList.toggle("online", connected && !stale);
  one("span", sync).textContent = stale
    ? "Retry"
    : connected
      ? "Live"
      : "Refresh";
}
function updateTime() {
  const now = Date.now() + offset;
  for (const el of all("[data-deadline]")) {
    const seconds = Math.max(
      0,
      Math.ceil((Number(el.dataset.deadline) - now) / 1000),
    );
    one("time", el).textContent = seconds
      ? Math.floor(seconds / 60) + ":" + String(seconds % 60).padStart(2, "0")
      : "Checking expiry";
    if (!seconds) {
      all("button", el).forEach((b) => (b.disabled = true));
      one(".expiry-note", el).hidden = false;
      if (Date.now() - last > 1200) refresh();
    }
  }
  for (const el of all("[data-age]")) {
    const minutes = Math.max(
      0,
      Math.floor((now - Number(el.dataset.age)) / 60000),
    );
    el.textContent = minutes ? minutes + " min in queue" : "Just added";
  }
}
function patch(old, next) {
  const query = one("#search")?.value || "";
  const active = document.activeElement;
  const selection = active?.selectionStart;
  const end = active?.selectionEnd;
  morphdom(old, next, {
    onBeforeElUpdated(a, b) {
      if (a.tagName === "DETAILS") b.open = a.open;
      if (a.dataset.dirty) {
        if (a.dataset.version !== b.dataset.version) {
          if (
            ["product-", "measure-", "edit-", "add-"].some((prefix) =>
              a.id.startsWith(prefix),
            )
          ) {
            if (!one(".conflict", a)) {
              const box = document.createElement("div");
              box.className = "conflict";
              const current = one("[name=price]", b);
              box.textContent =
                (current ? "Current price $" + current.value + ". " : "") +
                "This record changed. Your draft is still here. ";
              const reload = document.createElement("button");
              reload.type = "button";
              reload.className = "secondary";
              reload.textContent = "Load latest";
              reload.onclick = () => {
                delete a.dataset.dirty;
                refresh();
              };
              box.append(reload);
              a.append(box);
              all("button:not([type=button])", a).forEach(
                (btn) => (btn.disabled = true),
              );
            }
          } else if (a.id === "checkout") return true;
          else if (one("[name=version]", a))
            one("[name=version]", a).value = one("[name=version]", b).value;
        }
        if (
          ["add-", "edit-", "measure-"].some((prefix) =>
            a.id.startsWith(prefix),
          ) &&
          !one(".conflict", a)
        ) {
          one("[name=version]", a).value = one("[name=version]", b).value;
        }
        return false;
      }
      if (a.id === "search") return false;
      return true;
    },
  });
  if (one("#search")) one("#search").value = query;
  if (
    active?.isConnected &&
    selection != null &&
    active.selectionStart !== selection
  )
    active.setSelectionRange(selection, end);
  filter();
  updateTime();
}
async function refresh() {
  if (busy) {
    queued = true;
    return;
  }
  busy = true;
  last = Date.now();
  try {
    const r = await fetch(location.href, {
      cache: "no-store",
      headers: { "X-Shop-Refresh": "background" },
      signal: AbortSignal.timeout(5000),
    });
    if (r.status === 403) {
      location.replace("/?ended=1");
      return;
    }
    if (!r.ok) throw Error();
    const page = new DOMParser().parseFromString(await r.text(), "text/html");
    if (page.body.dataset.handle !== handle) {
      location.replace("/?ended=1");
      return;
    }
    const old = one("#main"),
      next = one("#main", page);
    // Only one snapshot is in flight. Later hints queue a fresh read.
    offset = Number(next.dataset.now) - Date.now();
    patch(old, next);
    stale = false;
  } catch {
    stale = true;
    notice("View may be out of date. Refresh before continuing.");
  } finally {
    busy = false;
    connection();
    if (queued) {
      queued = false;
      setTimeout(refresh, 40);
    }
  }
}
document.addEventListener("input", (e) => {
  if (e.target.id === "search") filter();
  else if (e.target.form) e.target.form.dataset.dirty = "true";
});
document.addEventListener("submit", async (event) => {
  const form = event.target;
  if (!form.matches('form[action="/command"]')) return;
  event.preventDefault();
  if (form.dataset.sending) return;
  if (stale) {
    await refresh();
    return;
  }
  const data = new FormData(form, event.submitter);
  const body = new URLSearchParams();
  for (const [k, v] of data.entries()) body.set(k, v);
  const key = form.dataset.request || crypto.randomUUID();
  form.dataset.request = key;
  form.dataset.sending = "true";
  const button = event.submitter;
  const task = form.closest(".task");
  const entered = document.activeElement;
  let saved = false;
  if (button) button.disabled = true;
  try {
    const r = await fetch("/command", {
      method: "POST",
      body,
      headers: {
        Accept: "application/json",
        "X-CSRF-TOKEN": csrf,
        "Idempotency-Key": key,
      },
      signal: AbortSignal.timeout(8000),
    });
    if ([401, 419].includes(r.status)) {
      location.replace("/?ended=1");
      return;
    }
    const result = await r.json();
    delete form.dataset.request;
    if (!r.ok) {
      notice(messages[result.error] || "Could not save. Check your changes.");
      await refresh();
      return;
    }
    saved = true;
    delete form.dataset.dirty;
    if (body.get("action") === "place") {
      location.assign("/?role=customer&tab=orders");
      return;
    }
    notice(
      {
        set: "Basket updated",
        answer:
          result.outcome === "Expired"
            ? "The deadline passed. This item was omitted."
            : result.outcome === "Approved"
              ? "Pack approved"
              : "Pack declined",
        offer: "Catalogue saved",
        submit: "Sent for confirmation",
        withdraw: "Withdrawal requested",
        measure: "Quantity recorded",
      }[body.get("action")] || "Changes saved",
    );
    await refresh();
  } catch {
    notice("Connection interrupted. Retry to check the result.");
  } finally {
    delete form.dataset.sending;
    if (button?.isConnected && !one(".conflict", form)) button.disabled = false;
    if (task && document.activeElement === document.body) {
      const current = document.getElementById(task.id);
      const retry =
        !saved &&
        form.isConnected &&
        (one("input:not([type=hidden])", form) || entered);
      const next =
        current &&
        (one(".measure input[name=quantity]", current) ||
          one("button[data-finish]:enabled", current) ||
          one("h2", current));
      (retry || next || sync).focus();
    }
  }
});
window.Pusher = Pusher;
const echo = new Echo({
  broadcaster: "reverb",
  key,
  wsHost: location.hostname,
  wssPort: Number(location.port),
  forceTLS: true,
  enabledTransports: ["ws", "wss"],
  disableStats: true,
  authEndpoint: "/broadcasting/auth",
  auth: { headers: { "X-CSRF-TOKEN": csrf, Accept: "application/json" } },
});
echo.connector.pusher.connection.bind("state_change", ({ current }) => {
  if (current !== "connected") {
    const lost = connected;
    connected = false;
    connection();
    if (lost && navigator.onLine) refresh();
  }
});
const seen = new Map();
echo
  .join("session." + handle)
  .here(() => {
    connected = true;
    connection();
    refresh();
  })
  .listen(".refresh", (e) => {
    if ((seen.get(e.source) ?? -1) >= e.revision) return;
    seen.set(e.source, e.revision);
    refresh();
  })
  .error(() => {
    connected = false;
    connection();
  });
sync.onclick = refresh;
window.addEventListener("focus", refresh);
window.addEventListener("offline", () => {
  connected = false;
  stale = true;
  connection();
  notice("You’re offline. Reconnect to check the latest changes.");
});
window.addEventListener("online", () => {
  connected =
    echo.connector.pusher.connection.state === "connected" &&
    echo.connector.pusher.channel("presence-session." + handle)?.subscribed ===
      true;
  refresh();
});
document.addEventListener("visibilitychange", () => {
  if (!document.hidden) refresh();
});
setInterval(() => {
  updateTime();
  if (
    !document.hidden &&
    Date.now() - last >
      (!connected || one("[data-deadline]")
        ? 5000
        : role === "picker"
          ? 15000
          : 45000)
  )
    refresh();
}, 1000);
updateTime();

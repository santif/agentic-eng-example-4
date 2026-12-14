"""Generate development-only secrets and an isolated Keycloak realm."""

import json
import os
import secrets
import subprocess
from pathlib import Path

local = Path(".local")
local.mkdir(mode=0o700, exist_ok=True)
env = Path(".env")
if not env.exists():
    names = [
        "PG",
        "SALES",
        "FULFILLMENT",
        "WEB",
        "IDP",
        "CACHE",
        "BROKER",
        "ADMIN",
        "CLIENT",
        "TEST",
        "REVERB",
        "DEMO",
    ]
    values = {n + "_SECRET": secrets.token_hex(16) for n in names}
    values.update(APP_KEY=secrets.token_hex(16), REVERB_APP_KEY=secrets.token_hex(10))
    env.touch(mode=0o600, exist_ok=False)
    env.write_text("".join(f"{k}={v}\n" for k, v in values.items()))
v = dict(line.split("=", 1) for line in env.read_text().splitlines() if "=" in line)
if "INGRESS_SECRET" not in v:
    v["INGRESS_SECRET"] = secrets.token_hex(32)
    with env.open("a") as stream:
        stream.write("INGRESS_SECRET=" + v["INGRESS_SECRET"] + "\n")
if "TEST_SECRET" not in v:
    v["TEST_SECRET"] = secrets.token_hex(16)
    with env.open("a") as stream:
        stream.write("TEST_SECRET=" + v["TEST_SECRET"] + "\n")
if not (local / "tls.key").exists():
    subprocess.run(
        [
            "openssl",
            "req",
            "-x509",
            "-newkey",
            "rsa:2048",
            "-nodes",
            "-days",
            "365",
            "-subj",
            "/CN=localhost",
            "-addext",
            "subjectAltName=DNS:localhost,IP:127.0.0.1",
            "-addext",
            "basicConstraints=critical,CA:FALSE",
            "-keyout",
            str(local / "tls.key"),
            "-out",
            str(local / "tls.pem"),
        ],
        check=True,
        stderr=subprocess.DEVNULL,
    )
roles = ["merchant", "customer", "picker"]
people = {
    "olive": ["customer"],
    "sage": ["customer"],
    "mira": ["merchant"],
    "finn": ["picker"],
    "robin": ["picker"],
    "alex": roles,
}
users = [
    dict(
        username=u,
        firstName=u.title(),
        lastName="Market",
        email=u + "@example.test",
        emailVerified=True,
        enabled=True,
        realmRoles=r,
        credentials=[dict(type="password", value=v["DEMO_SECRET"], temporary=False)],
    )
    for u, r in people.items()
]
audience = dict(
    name="shop audience",
    protocol="openid-connect",
    protocolMapper="oidc-audience-mapper",
    config={
        "included.custom.audience": "shop-api",
        "access.token.claim": "true",
        "id.token.claim": "false",
    },
)
web = dict(
    clientId="shop-web",
    enabled=True,
    secret=v["CLIENT_SECRET"],
    publicClient=False,
    standardFlowEnabled=True,
    directAccessGrantsEnabled=False,
    redirectUris=["https://localhost:19443/callback"],
    attributes={
        "pkce.code.challenge.method": "S256",
        "backchannel.logout.url": "http://127.0.0.1:19401/api/logout",
        "backchannel.logout.session.required": "true",
        "post.logout.redirect.uris": "https://localhost:19443/",
    },
)
test = dict(
    clientId="shop-test",
    enabled=True,
    secret=v["TEST_SECRET"],
    publicClient=False,
    standardFlowEnabled=False,
    directAccessGrantsEnabled=True,
    protocolMappers=[audience],
)
public = dict(
    clientId="shop-api-client",
    enabled=True,
    publicClient=True,
    standardFlowEnabled=True,
    directAccessGrantsEnabled=False,
    redirectUris=["http://127.0.0.1:19445/callback"],
    attributes={"pkce.code.challenge.method": "S256"},
    protocolMappers=[audience],
)
realm = dict(
    realm="shop",
    enabled=True,
    displayName="The Shop",
    sslRequired="external",
    accessTokenLifespan=120,
    ssoSessionIdleTimeout=1800,
    roles={"realm": [dict(name=r) for r in roles]},
    clients=[
        web,
        public,
        test,
        dict(test, clientId="shop-wrong-audience", protocolMappers=[]),
    ],
    users=users,
)
(local / "shop-realm.json").write_text(json.dumps(realm, indent=2))
os.chmod(local / "shop-realm.json", 0o644)

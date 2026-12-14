use crate::{env, now};
use anyhow::{Context, ensure};
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode, decode_header, jwk::JwkSet};
use laravel::auth::Auth;
use laravel::{
    auth::{Authenticatable, RequestGuard, UserProvider},
    crypt,
    hash::PasswordHash,
    prelude::*,
};
use openidconnect::{
    AuthorizationCode, ClientId, ClientSecret, CsrfToken, IssuerUrl, Nonce, OAuth2TokenResponse,
    PkceCodeChallenge, PkceCodeVerifier, RedirectUrl, Scope, TokenResponse,
    core::{CoreAuthenticationFlow, CoreClient, CoreProviderMetadata},
};
use redis::{AsyncCommands, aio::ConnectionManager};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::HashMap, time::Duration};
use tokio::sync::{Mutex, OnceCell};
use uuid::Uuid;

pub const ROLES: [&str; 3] = ["customer", "merchant", "picker"];
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub sub: String,
    pub name: String,
    pub roles: Vec<String>,
    pub handle: String,
    pub sid: String,
    pub issued: i64,
    pub checked: i64,
    pub created: i64,
    #[serde(default)]
    pub refresh: String,
}
impl User {
    pub fn has(&self, role: &str) -> bool {
        self.roles.iter().any(|r| r == role)
    }
}
impl Authenticatable for User {
    type Id = String;
    fn auth_id(&self) -> String {
        self.handle.clone()
    }
    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }
    fn remember_token(&self) -> Option<&str> {
        None
    }
}
#[laravel::container::singleton]
pub struct Users;
impl UserProvider for Users {
    type User = User;
    async fn find(&self, id: &String) -> laravel::Result<Option<User>> {
        Ok(active(id).await?)
    }
    async fn find_for_login(&self, _: &str) -> laravel::Result<Option<User>> {
        Ok(None)
    }
    async fn update_password(&self, _: &User, _: &PasswordHash) -> laravel::Result<()> {
        Ok(())
    }
    async fn update_remember_token(&self, _: &User, _: &str) -> laravel::Result<()> {
        Ok(())
    }
}

pub async fn connection() -> anyhow::Result<ConnectionManager> {
    static REDIS: OnceCell<ConnectionManager> = OnceCell::const_new();
    Ok(REDIS
        .get_or_try_init(|| async {
            redis::Client::open(env("REDIS_URL"))?
                .get_connection_manager()
                .await
        })
        .await?
        .clone())
}
fn http() -> anyhow::Result<reqwest::Client> {
    static CLIENT: std::sync::OnceLock<reqwest::Client> = std::sync::OnceLock::new();
    if let Some(client) = CLIENT.get() {
        return Ok(client.clone());
    }
    let cert = std::fs::read(format!("{}/.local/tls.pem", env("SHOP_ROOT")))?;
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(5))
        .add_root_certificate(reqwest::Certificate::from_pem(&cert)?)
        .build()?;
    Ok(CLIENT.get_or_init(|| client).clone())
}
async fn signing_key(kid: &str) -> anyhow::Result<DecodingKey> {
    static KEYS: Mutex<Option<(i64, JwkSet)>> = Mutex::const_new(None);
    let mut cache = KEYS.lock().await;
    if let Some((at, keys)) = &*cache {
        let age = now() - at;
        if age < 60_000 {
            if let Some(key) = keys.find(kid) {
                return Ok(DecodingKey::from_jwk(key)?);
            }
            ensure!(age >= 2_000, "unknown key");
        }
    }
    let keys: JwkSet = http()?
        .get(format!("{}/protocol/openid-connect/certs", env("ISSUER")))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let key = keys.find(kid).map(DecodingKey::from_jwk).transpose()?;
    *cache = Some((now(), keys));
    key.context("unknown key")
}
async fn discovery(client: &reqwest::Client) -> anyhow::Result<CoreProviderMetadata> {
    Ok(CoreProviderMetadata::discover_async(IssuerUrl::new(env("ISSUER"))?, client).await?)
}
fn query(r: &Request) -> HashMap<String, String> {
    url::form_urlencoded::parse(r.uri().query().unwrap_or_default().as_bytes())
        .into_owned()
        .collect()
}
pub async fn login(request: Request) -> laravel::Result<Redirect> {
    let client = CoreClient::from_provider_metadata(
        discovery(&http()?).await?,
        ClientId::new("shop-web".into()),
        Some(ClientSecret::new(env("CLIENT_SECRET"))),
    )
    .set_redirect_uri(RedirectUrl::new(format!("{}/callback", env("APP_URL")))?);
    let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
    let (url, state, nonce) = client
        .authorize_url(
            CoreAuthenticationFlow::AuthorizationCode,
            CsrfToken::new_random,
            Nonce::new_random,
        )
        .add_scope(Scope::new("profile".into()))
        .set_pkce_challenge(challenge)
        .url();
    request.session()?.put(
        "challenge",
        (state.secret(), nonce.secret(), verifier.secret(), now()),
    );
    Ok(Redirect::to(url.to_string()))
}

async fn claims(token: &str, audience: Option<&str>) -> anyhow::Result<Value> {
    let header = decode_header(token)?;
    ensure!(header.alg == Algorithm::RS256, "invalid algorithm");
    let key = signing_key(&header.kid.context("missing key")?).await?;
    let mut v = Validation::new(Algorithm::RS256);
    v.leeway = 0;
    v.validate_nbf = true;
    v.set_issuer(&[env("ISSUER")]);
    v.required_spec_claims.insert("iss".into());
    if let Some(aud) = audience {
        v.set_audience(&[aud]);
        v.required_spec_claims.insert("aud".into());
    } else {
        v.validate_aud = false
    }
    let data = decode::<Value>(token, &key, &v)?.claims;
    ensure!(
        data["iat"].as_i64().is_some_and(|i| i <= now() / 1000 + 5),
        "invalid issue time"
    );
    Ok(data)
}
fn user_from(c: &Value) -> anyhow::Result<User> {
    ensure!(c["typ"] == "Bearer", "wrong token type");
    let mut roles = c["realm_access"]["roles"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|r| ROLES.contains(r))
        .map(str::to_owned)
        .collect::<Vec<_>>();
    roles.sort();
    roles.dedup();
    ensure!(!roles.is_empty(), "missing role");
    Ok(User {
        sub: c["sub"].as_str().context("no sub")?.into(),
        name: c["preferred_username"].as_str().unwrap_or("Member").into(),
        roles,
        sid: c["sid"].as_str().context("no sid")?.into(),
        issued: c["iat"].as_i64().context("no iat")?,
        handle: Uuid::new_v4().to_string(),
        created: now(),
        checked: now(),
        refresh: String::new(),
    })
}
pub async fn callback(auth: Auth<User>, r: Request) -> laravel::Result<Response> {
    let q = query(&r);
    let Some((state, nonce, verifier, at)) = r
        .session()?
        .pull::<(String, String, String, i64)>("challenge")
    else {
        return Ok(StatusCode::FORBIDDEN.into_response());
    };
    if q.get("state") != Some(&state) || now() - at > 300_000 || !q.contains_key("code") {
        return Ok(StatusCode::FORBIDDEN.into_response());
    }
    let h = http()?;
    let client = CoreClient::from_provider_metadata(
        discovery(&h).await?,
        ClientId::new("shop-web".into()),
        Some(ClientSecret::new(env("CLIENT_SECRET"))),
    )
    .set_redirect_uri(RedirectUrl::new(format!("{}/callback", env("APP_URL")))?);
    let tokens = client
        .exchange_code(AuthorizationCode::new(q["code"].clone()))?
        .set_pkce_verifier(PkceCodeVerifier::new(verifier))
        .request_async(&h)
        .await?;
    let id = tokens.id_token().context("missing identity")?;
    let proof = client.id_token_verifier();
    let verified = id.claims(&proof, &Nonce::new(nonce))?;
    let c = claims(tokens.access_token().secret(), None).await?;
    let mut u = user_from(&c)?;
    if verified.subject().as_str() != u.sub || c["azp"] != "shop-web" || revoked(&u).await? {
        return Ok(StatusCode::FORBIDDEN.into_response());
    }
    u.refresh = crypt::encrypt_string(
        tokens
            .refresh_token()
            .context("refresh unavailable")?
            .secret(),
    )?;
    let mut con = connection().await?;
    if let Some(old) = auth.user().await? {
        forget(&old.handle).await?
    }
    auth.login(&u).await?;
    r.session()?.put("id_hint", id.to_string());
    let _: () = con
        .set_ex(
            format!("login:{}", u.handle),
            serde_json::to_string(&u)?,
            1800,
        )
        .await?;
    let _: () = con.zadd("live", &u.handle, now() + 1_800_000).await?;
    Ok(Redirect::to("/").into_response())
}
async fn revoked(u: &User) -> anyhow::Result<bool> {
    let mut db = connection().await?;
    let sid: bool = db.exists(format!("revoked:{}", u.sid)).await?;
    let before: Option<i64> = db.get(format!("before:{}", u.sub)).await?;
    Ok(sid || before.is_some_and(|t| u.issued <= t))
}
async fn forget(handle: &str) -> anyhow::Result<()> {
    let mut db = connection().await?;
    let _: () = db.del(format!("login:{handle}")).await?;
    let _: () = db.zrem("live", handle).await?;
    Ok(())
}
pub async fn active(handle: &str) -> anyhow::Result<Option<User>> {
    let raw: Option<String> = connection().await?.get(format!("login:{handle}")).await?;
    let Some(raw) = raw else { return Ok(None) };
    let u: User = serde_json::from_str(&raw)?;
    if now() - u.created >= 28_800_000 || now() - u.checked >= FRESHNESS_MS || revoked(&u).await? {
        return Ok(None);
    }
    Ok(Some(u))
}
pub async fn touch(u: &User) -> anyhow::Result<()> {
    let mut db = connection().await?;
    let _:i64=redis::cmd("EVAL")
        .arg("if redis.call('EXPIRE',KEYS[1],1800)==1 then redis.call('ZADD','live',ARGV[1],ARGV[2]) return 1 end return 0")
        .arg(1).arg(format!("login:{}",u.handle)).arg(now()+1_800_000).arg(&u.handle)
        .query_async(&mut db).await?;
    Ok(())
}
pub async fn handles() -> anyhow::Result<Vec<String>> {
    let mut db = connection().await?;
    let _: () = redis::cmd("ZREMRANGEBYSCORE")
        .arg("live")
        .arg(0)
        .arg(now())
        .query_async(&mut db)
        .await?;
    Ok(db.zrange("live", 0, -1).await?)
}
pub const FRESHNESS_MS: i64 = 60_000;
pub const CHECK_INTERVAL_MS: i64 = 15_000;
pub async fn refresh(handle: &str) -> anyhow::Result<()> {
    let mut db = connection().await?;
    let key = format!("login:{handle}");
    let Some(raw) = db.get::<_, Option<String>>(&key).await? else {
        return Ok(());
    };
    let mut u: User = serde_json::from_str(&raw)?;
    let start = now();
    if start - u.checked < CHECK_INTERVAL_MS {
        return Ok(());
    }
    if revoked(&u).await? || start - u.created >= 28_800_000 {
        return forget(handle).await;
    }
    let token =
        crypt::decrypt_string(&u.refresh).map_err(|_| anyhow::anyhow!("invalid session"))?;
    let result = http()?
        .post(format!("{}/protocol/openid-connect/token", env("ISSUER")))
        .basic_auth("shop-web", Some(env("CLIENT_SECRET")))
        .form(&[
            ("grant_type", "refresh_token"),
            ("refresh_token", token.as_str()),
        ])
        .send()
        .await?;
    if result.status() == 400 || result.status() == 401 {
        return forget(handle).await;
    }
    let result: Value = result.error_for_status()?.json().await?;
    let c = claims(
        result["access_token"]
            .as_str()
            .context("missing refreshed token")?,
        None,
    )
    .await?;
    let Ok(new) = user_from(&c) else {
        return forget(handle).await;
    };
    if new.sub != u.sub || new.sid != u.sid || c["azp"] != "shop-web" || new.roles != u.roles {
        return forget(handle).await;
    }
    u.checked = start;
    if let Some(rt) = result["refresh_token"].as_str() {
        u.refresh = crypt::encrypt_string(rt).map_err(|_| anyhow::anyhow!("invalid refresh"))?
    }
    replace_existing(&key, &raw, &serde_json::to_string(&u)?).await?;
    Ok(())
}
async fn replace_existing(key: &str, expected: &str, current: &str) -> anyhow::Result<bool> {
    let mut db = connection().await?;
    let updated:i64=redis::cmd("EVAL")
        .arg("if redis.call('GET',KEYS[1])==ARGV[1] then redis.call('SET',KEYS[1],ARGV[2],'KEEPTTL') return 1 end return 0")
        .arg(1).arg(key).arg(expected).arg(current).query_async(&mut db).await?;
    Ok(updated == 1)
}

pub async fn next_hint(handle: &str, source: &str, revision: i64) -> anyhow::Result<Option<i64>> {
    let mut db = connection().await?;
    // Compare the private source position, expose only an expiring session-local sequence.
    let next = redis::cmd("EVAL")
        .arg(
            "
        if redis.call('EXISTS',KEYS[1])==0 then return nil end
        local old=tonumber(redis.call('HGET',KEYS[2],'last') or '-1')
        if old>tonumber(ARGV[1]) then return nil end
        if old==tonumber(ARGV[1]) then return tonumber(redis.call('HGET',KEYS[2],'sequence')) end
        redis.call('HSET',KEYS[2],'last',ARGV[1])
        local seq=redis.call('HINCRBY',KEYS[2],'sequence',1)
        redis.call('EXPIRE',KEYS[2],28800)
        return seq",
        )
        .arg(2)
        .arg(format!("login:{handle}"))
        .arg(format!("hint:{handle}:{source}"))
        .arg(revision)
        .query_async(&mut db)
        .await?;
    Ok(next)
}
pub async fn logout(auth: Auth<User>, request: Request) -> laravel::Result<Redirect> {
    if let Some(user) = auth.user().await? {
        forget(&user.handle).await?
    }
    let hint = request.session()?.pull::<String>("id_hint");
    auth.logout().await?;
    request.session()?.invalidate()?;
    let mut url = url::Url::parse(&format!("{}/protocol/openid-connect/logout", env("ISSUER")))?;
    if let Some(id) = hint {
        url.query_pairs_mut()
            .append_pair("id_token_hint", &id)
            .append_pair("post_logout_redirect_uri", &format!("{}/", env("APP_URL")));
    }
    Ok(Redirect::to(url.to_string()))
}
pub async fn backchannel(r: Request) -> laravel::Result<StatusCode> {
    let Some(body) = r.content() else {
        return Ok(StatusCode::BAD_REQUEST);
    };
    let Some((_, token)) = url::form_urlencoded::parse(body).find(|(k, _)| k == "logout_token")
    else {
        return Ok(StatusCode::BAD_REQUEST);
    };
    let Ok(c) = claims(&token, Some("shop-web")).await else {
        return Ok(StatusCode::BAD_REQUEST);
    };
    accept_verified_logout(&c).await
}
async fn accept_verified_logout(c: &Value) -> laravel::Result<StatusCode> {
    let Some(jti) = c["jti"].as_str().filter(|v| !v.is_empty()) else {
        return Ok(StatusCode::BAD_REQUEST);
    };
    let issued = c["iat"].as_i64().unwrap_or_default();
    if c.get("nonce").is_some()
        || !c["events"]["http://schemas.openid.net/event/backchannel-logout"].is_object()
        || issued < now() / 1000 - 180
    {
        return Ok(StatusCode::BAD_REQUEST);
    }
    let mut db = connection().await?;
    let (key, value) = if let Some(sid) = c["sid"].as_str() {
        (format!("revoked:{sid}"), 1)
    } else if let Some(sub) = c["sub"].as_str() {
        (format!("before:{sub}"), issued)
    } else {
        return Ok(StatusCode::BAD_REQUEST);
    };
    let _:i64=redis::cmd("EVAL").arg("if redis.call('EXISTS',KEYS[1])==1 then return 0 end redis.call('SET',KEYS[1],1,'EX',300) if tonumber(redis.call('GET',KEYS[2]) or '0')<tonumber(ARGV[1]) then redis.call('SET',KEYS[2],ARGV[1],'EX',28800) end return 1").arg(2).arg(format!("logout:{jti}")).arg(key).arg(value).query_async(&mut db).await?;
    Ok(StatusCode::OK)
}
#[laravel::container::singleton]
pub struct Api;
impl RequestGuard for Api {
    type User = User;
    async fn user(&self, r: &Request) -> laravel::Result<Option<User>> {
        let Some(token) = r.bearer_token() else {
            return Ok(None);
        };
        let Ok(c) = claims(token, Some("shop-api")).await else {
            return Ok(None);
        };
        let Ok(u) = user_from(&c) else {
            return Ok(None);
        };
        if !u.has("customer")
            || !matches!(c["azp"].as_str(), Some("shop-test" | "shop-api-client"))
            || !c["exp"]
                .as_i64()
                .and_then(|exp| exp.checked_sub(u.issued))
                .is_some_and(|life| (1..=120).contains(&life))
            || revoked(&u).await?
        {
            return Ok(None);
        }
        Ok(Some(u))
    }
}

pub fn channels(channel: &mut laravel::broadcast::Channels) {
    channel.presence("session.{handle}", subscribe);
}
async fn subscribe(
    Params(handle): Params<String>,
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Option<laravel::broadcast::Member>> {
    if user.handle != handle {
        return Ok(None);
    }
    Ok(Some(laravel::broadcast::Member::new(handle, json!({}))?))
}
pub async fn live(Authenticated(user): Authenticated<User>) -> Json<Value> {
    Json(json!({"handle":user.handle}))
}
pub async fn check(r: Request) -> laravel::Result<StatusCode> {
    if r.header("x-ingress") == Some(env("INGRESS_SECRET").as_str())
        && active(r.header("x-live").unwrap_or_default())
            .await?
            .is_some()
    {
        return Ok(StatusCode::NO_CONTENT);
    }
    Ok(StatusCode::FORBIDDEN)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn example(sub: &str, sid: &str, roles: Value) -> User {
        user_from(&json!({"typ":"Bearer","realm_access":{"roles":roles},"sub":sub,"sid":sid,"iat":now()/1000})).unwrap()
    }
    #[test]
    fn role_order_is_irrelevant() {
        let a = example("demo", "one", json!(["merchant", "picker", "customer"]));
        let b = example(
            "demo",
            "one",
            json!(["picker", "customer", "merchant", "guest", "merchant"]),
        );
        assert_eq!(a.roles, b.roles);
        assert_eq!(a.roles[0], "customer");
    }
    #[tokio::test]
    #[ignore = "requires the local session registry"]
    async fn registry_rejects_stale_updates_and_replayed_logout() -> anyhow::Result<()> {
        let sub = Uuid::new_v4().to_string();
        let jti = Uuid::new_v4().to_string();
        let user = example(&sub, &sub, json!(["customer"]));
        let mut db = connection().await?;
        let key = format!("login:{}", user.handle);
        let _: () = db.set_ex(&key, "original", 60).await?;
        assert!(replace_existing(&key, "original", "rotated").await?);
        assert!(!replace_existing(&key, "original", "stale").await?);
        assert_eq!(next_hint(&user.handle, "sales", 1825).await?, Some(1));
        assert_eq!(next_hint(&user.handle, "sales", 1825).await?, Some(1));
        assert_eq!(next_hint(&user.handle, "sales", 1824).await?, None);
        assert_eq!(next_hint(&user.handle, "sales", 3400).await?, Some(2));
        forget(&user.handle).await?;
        touch(&user).await?;
        assert!(!replace_existing(&key, "rotated", "stale").await?);
        assert_eq!(next_hint(&user.handle, "sales", 3401).await?, None);
        assert!(!revoked(&user).await?);
        let mut proof = json!({"sub":sub,"jti":jti,"iat":user.issued,"events":{"http://schemas.openid.net/event/backchannel-logout":{}}});
        proof["nonce"] = json!("invalid");
        assert_eq!(
            accept_verified_logout(&proof).await.unwrap(),
            StatusCode::BAD_REQUEST
        );
        proof.as_object_mut().unwrap().remove("nonce");
        assert_eq!(
            accept_verified_logout(&proof).await.unwrap(),
            StatusCode::OK
        );
        assert!(revoked(&user).await?);
        let mut newer = user.clone();
        newer.issued += 1;
        proof["iat"] = json!(newer.issued);
        assert_eq!(
            accept_verified_logout(&proof).await.unwrap(),
            StatusCode::OK
        );
        assert!(!revoked(&newer).await?);
        let _: () = db
            .del(&[
                format!("logout:{jti}"),
                format!("before:{sub}"),
                format!("hint:{}:sales", user.handle),
            ])
            .await?;
        Ok(())
    }
}

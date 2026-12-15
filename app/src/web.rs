use crate::{
    env,
    identity::{self, User},
    now, services,
};
use fulfillment::queries::{ListPreparations, QueueRead};
use laravel::auth::Auth;
use laravel::{auth::Authenticate, prelude::*};
use sales::queries::{GetShop, ListMyOrders, ListOffers, ShopReads};
use serde_json::{Value, json};
use std::collections::HashMap;

pub fn routes(r: &mut Router) {
    r.get("/", home);
    r.get("/login", identity::login);
    r.get("/callback", identity::callback);
    r.post("/logout", identity::logout);
    r.get("/live", identity::live);
    r.post("/command", command);
    r.get("/health", async || "ok");
    r.fallback(async || {
        (
            StatusCode::NOT_FOUND,
            view("unavailable", json!({"missing":true})),
        )
    });
}
pub fn api(r: &mut Router) {
    r.post("/logout", identity::backchannel);
    r.get("/live-check", identity::check);
    r.middleware(Authenticate::via::<identity::Api>())
        .group(|r| {
            r.get("/shop", shop);
            r.post("/commands", api_command);
        });
}

// serde_json preserves decimal tokens with a private map representation.
// Export plain text for MiniJinja without losing precision in JSON requests.
fn display_numbers(value: &mut Value) {
    match value {
        Value::Number(n) => *value = Value::String(n.to_string()),
        Value::Array(a) => a.iter_mut().for_each(display_numbers),
        Value::Object(m) => m.values_mut().for_each(display_numbers),
        _ => {}
    }
}
async fn home(auth: Auth<User>, r: Request) -> laravel::Result<Response> {
    let Some(u) = auth.user().await? else {
        return Ok(
            view("welcome", json!({"ended":r.uri().query()==Some("ended=1")})).into_response(),
        );
    };
    let params: HashMap<_, _> =
        url::form_urlencoded::parse(r.uri().query().unwrap_or_default().as_bytes())
            .into_owned()
            .collect();
    let role = params.get("role").unwrap_or(&u.roles[0]);
    if !u.has(role) {
        return Ok((
            StatusCode::FORBIDDEN,
            view("unavailable", json!({"missing":false})),
        )
            .into_response());
    }
    if r.header("x-shop-refresh") != Some("background") {
        identity::touch(&u).await?;
    }
    let s = services().await?;
    let mut data = if role == "picker" {
        json!(
            s.fulfillment
                .list_preparations(ListPreparations {
                    picker: &u.sub,
                    now: messages::DecisionTime(now())
                })
                .await?
        )
    } else if role == "merchant" {
        json!(s.sales.list_offers(ListOffers).await?)
    } else if params.get("tab").is_some_and(|tab| tab == "orders") {
        json!({"orders":s.sales.list_my_orders(ListMyOrders { customer: &u.sub }).await?})
    } else {
        json!(s.sales.get_shop(GetShop { customer: &u.sub }).await?)
    };
    display_numbers(&mut data);
    Ok(view("shop",json!({"role":role,"roles":u.roles,"name":u.name,"data":data,"csrf":r.session()?.token(),"handle":u.handle,
 "reverb":env("REVERB_APP_KEY"),"tab":params.get("tab").map_or("market",String::as_str),"now":now().to_string()})).into_response())
}
async fn shop(Authenticated(u): Authenticated<User>) -> laravel::Result<Json<Value>> {
    Ok(Json(json!(
        services()
            .await?
            .sales
            .get_shop(GetShop { customer: &u.sub })
            .await?
    )))
}
fn error(code: StatusCode, why: &str) -> Response {
    (code, Json(json!({"error":why}))).into_response()
}
fn fields(r: &Request) -> Option<Value> {
    let body = r.content()?;
    if body.len() > 16384 {
        return None;
    }
    if r.header("content-type").is_some_and(|h| {
        h.split(';')
            .next()
            .is_some_and(|v| v.trim().eq_ignore_ascii_case("application/json"))
    }) {
        return serde_json::from_slice(body).ok();
    }
    let mut result = json!({});
    for (k, v) in url::form_urlencoded::parse(body) {
        if k == "_token" {
            continue;
        }
        if matches!(k.as_ref(), "advance" | "approve" | "published")
            && !matches!(&*v, "true" | "false" | "on" | "off" | "1" | "0")
        {
            return None;
        }
        result[k.as_ref()] = match k.as_ref() {
            "version" => json!(v.parse::<u64>().ok()?),
            "advance" | "approve" | "published" => json!(matches!(&*v, "true" | "on" | "1")),
            _ => json!(v),
        };
    }
    Some(result)
}
async fn api_command(
    Authenticated(u): Authenticated<User>,
    r: Request,
) -> laravel::Result<Response> {
    execute(&u, r, true).await
}
async fn command(Authenticated(u): Authenticated<User>, r: Request) -> laravel::Result<Response> {
    identity::touch(&u).await?;
    execute(&u, r, false).await
}
async fn execute(u: &User, r: Request, api: bool) -> laravel::Result<Response> {
    if api
        && !r.header("content-type").is_some_and(|h| {
            h.split(';')
                .next()
                .is_some_and(|v| v.trim().eq_ignore_ascii_case("application/json"))
        })
    {
        return Ok(error(StatusCode::BAD_REQUEST, "invalid_body"));
    }
    let Some(mut body) = fields(&r) else {
        return Ok(error(StatusCode::BAD_REQUEST, "invalid_body"));
    };
    let fallback = if api {
        None
    } else {
        body.as_object_mut().and_then(|o| o.remove("key"))
    };
    let Some(key) = r
        .header("idempotency-key")
        .or_else(|| fallback.as_ref()?.as_str())
    else {
        return Ok(error(StatusCode::BAD_REQUEST, "invalid_key"));
    };
    if key.trim().is_empty() || key.len() > 100 {
        return Ok(error(StatusCode::BAD_REQUEST, "invalid_key"));
    }
    let s = services().await?;
    let action = body["action"].as_str().unwrap_or_default().to_owned();
    if api && action == "offer" {
        return Ok(error(StatusCode::FORBIDDEN, "forbidden"));
    }
    let outcome = if matches!(
        action.as_str(),
        "claim" | "takeover" | "release" | "measure" | "withdraw" | "submit"
    ) {
        if api || !u.has("picker") {
            return Ok(error(StatusCode::FORBIDDEN, "forbidden"));
        }
        let Ok(cmd) = serde_json::from_value::<fulfillment::Command>(body) else {
            return Ok(error(StatusCode::UNPROCESSABLE_ENTITY, "invalid_input"));
        };
        s.fulfillment.execute(&u.sub, cmd, key).await?
    } else {
        let Ok(cmd) = serde_json::from_value::<sales::Command>(body) else {
            return Ok(error(StatusCode::UNPROCESSABLE_ENTITY, "invalid_input"));
        };
        if !u.has(cmd.role()) || (api && cmd.role() != "customer") {
            return Ok(error(StatusCode::FORBIDDEN, "forbidden"));
        }
        s.sales.execute(&u.sub, cmd, key).await?
    };
    Ok(match outcome {
        Ok(receipt) if api || r.wants_json() => Json(receipt).into_response(),
        Ok(_) => Redirect::to(match action.as_str() {
            "place" | "answer" => "/?role=customer&tab=orders",
            "offer" => "/?role=merchant",
            "set" | "refresh" => "/?role=customer",
            _ => "/?role=picker",
        })
        .into_response(),
        Err(messages::Refusal::NotFound) => error(StatusCode::NOT_FOUND, "not_found"),
        Err(messages::Refusal::NotAssigned) => error(StatusCode::FORBIDDEN, "not_assigned"),
        Err(messages::Refusal::InvalidKey) => error(StatusCode::BAD_REQUEST, "invalid_key"),
        Err(reason) => error(StatusCode::CONFLICT, reason.code()),
    })
}

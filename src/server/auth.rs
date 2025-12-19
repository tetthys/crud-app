// src/server/auth.rs
use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::server::state::AppState;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub username: String,
}

fn check_password(username: &str, password: &str) -> bool {
    (username == "admin" && password == "admin")
        || (username == "user" && password == "user")
}

// ---------------- SSR-only helpers ----------------
#[cfg(feature = "ssr")]
mod ssr {
    use super::*;

    use axum::http::header::{HeaderValue, SET_COOKIE};
    use axum_extra::extract::cookie::{Cookie, CookieJar};
    use leptos_axum::ResponseOptions;
    use uuid::Uuid;

    fn header_value(s: String) -> Result<HeaderValue, ServerFnError> {
        HeaderValue::from_str(&s)
            .map_err(|e| ServerFnError::new(format!("invalid header value: {e}")))
    }

    async fn read_sid_from_cookie() -> Result<Option<String>, ServerFnError> {
        use leptos_axum::extract;

        let jar: CookieJar = extract()
            .await
            .map_err(|e| ServerFnError::new(format!("cookie extract failed: {e}")))?;

        Ok(jar.get("sid").map(|c| c.value().to_string()))
    }

    fn set_cookie(
        res: &ResponseOptions,
        name: &str,
        value: &str,
    ) -> Result<(), ServerFnError> {
        let mut cookie = Cookie::new(name.to_string(), value.to_string());
        cookie.set_path("/");
        cookie.set_http_only(true);

        res.append_header(SET_COOKIE, header_value(cookie.to_string())?);
        Ok(())
    }

    fn clear_cookie(res: &ResponseOptions, name: &str) -> Result<(), ServerFnError> {
        let mut cookie = Cookie::new(name.to_string(), "".to_string());
        cookie.set_path("/");
        cookie.set_http_only(true);
        cookie.make_removal();

        res.append_header(SET_COOKIE, header_value(cookie.to_string())?);
        Ok(())
    }

    pub async fn login_impl(
        username: String,
        password: String,
    ) -> Result<(), ServerFnError> {
        let state = use_context::<AppState>()
            .ok_or_else(|| ServerFnError::new("missing AppState"))?;
        let res = use_context::<ResponseOptions>()
            .ok_or_else(|| ServerFnError::new("missing ResponseOptions"))?;

        if !super::check_password(&username, &password) {
            return Err(ServerFnError::new("invalid credentials"));
        }

        let sid = Uuid::new_v4().to_string();

        {
            let mut sessions = state.sessions.write().expect("sessions poisoned");
            sessions.insert(sid.clone(), username);
        }

        set_cookie(&res, "sid", &sid)?;
        Ok(())
    }

    pub async fn me_impl() -> Result<Option<User>, ServerFnError> {
        let state = use_context::<AppState>()
            .ok_or_else(|| ServerFnError::new("missing AppState"))?;

        let Some(sid) = read_sid_from_cookie().await? else {
            return Ok(None);
        };

        let sessions = state.sessions.read().expect("sessions poisoned");

        Ok(sessions
            .get(&sid)
            .map(|u| User { username: u.clone() }))
    }

    pub async fn logout_impl() -> Result<(), ServerFnError> {
        let state = use_context::<AppState>()
            .ok_or_else(|| ServerFnError::new("missing AppState"))?;
        let res = use_context::<ResponseOptions>()
            .ok_or_else(|| ServerFnError::new("missing ResponseOptions"))?;

        if let Some(sid) = read_sid_from_cookie().await? {
            let mut sessions = state.sessions.write().expect("sessions poisoned");
            sessions.remove(&sid);
        }

        clear_cookie(&res, "sid")?;
        Ok(())
    }
}

// ---------------- Server Functions (root scope) ----------------

#[server(Login, "/api")]
pub async fn login(
    username: String,
    password: String,
) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        return ssr::login_impl(username, password).await;
    }

    #[cfg(not(feature = "ssr"))]
    {
        let _ = (username, password);
        Err(ServerFnError::new("login called without ssr feature"))
    }
}

#[server(Me, "/api")]
pub async fn me() -> Result<Option<User>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        return ssr::me_impl().await;
    }

    #[cfg(not(feature = "ssr"))]
    {
        Err(ServerFnError::new("me called without ssr feature"))
    }
}

#[server(Logout, "/api")]
pub async fn logout() -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        return ssr::logout_impl().await;
    }

    #[cfg(not(feature = "ssr"))]
    {
        Err(ServerFnError::new("logout called without ssr feature"))
    }
}

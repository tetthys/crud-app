// src/server/auth.rs

use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use tetthys_auth::{Authenticatable, Authorizable};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: u64,
    pub username: String,
    pub roles: Vec<String>,
    pub perms: Vec<String>,
}

impl Authenticatable for User {
    type Id = u64;

    fn id(&self) -> Self::Id {
        self.id
    }

    fn display_name(&self) -> Option<String> {
        Some(self.username.clone())
    }
}

impl Authorizable for User {
    fn roles(&self) -> Vec<String> {
        self.roles.clone()
    }

    fn permissions(&self) -> Vec<String> {
        self.perms.clone()
    }
}

// English comment: simple role/perm policy for POC (can be normalized into tables later).
fn build_roles_perms(username: &str) -> (Vec<String>, Vec<String>) {
    if username == "admin" {
        (vec!["admin".to_string()], vec![])
    } else {
        (
            vec!["user".to_string()],
            vec!["posts.read".to_string(), "posts.write".to_string()],
        )
    }
}

#[cfg(feature = "ssr")]
mod ssr {
    use super::*;
    use std::cell::{Cell, RefCell};

    use axum::http::header::{HeaderValue, SET_COOKIE};
    use axum_extra::extract::cookie::Cookie;
    use leptos_axum::ResponseOptions;
    use sqlx::{MySqlPool, Row};
    use tetthys_auth::{
        AuthContext, AuthContextAccessor, AuthError, AuthProvider, AuthSession, AuthSessionAccessor,
    };
    use tokio::runtime::Handle;
    use uuid::Uuid;

    use crate::server::state::AppState;

    // English comment: request sid is set by Axum middleware (sync cookie parse).
    thread_local! {
        static REQ_SID: RefCell<Option<String>> = const { RefCell::new(None) };

        // English comment: tetthys-auth request scope pointers.
        static CTX_PTR: Cell<*const ()> = const { Cell::new(std::ptr::null()) };
        static SESS: RefCell<Option<&'static dyn AuthSession<User>>> = const { RefCell::new(None) };
    }

    pub fn set_request_sid_for_ssr(sid: Option<String>) {
        REQ_SID.with(|s| *s.borrow_mut() = sid);
    }

    fn request_sid() -> Option<String> {
        REQ_SID.with(|s| (*s.borrow()).clone())
    }

    fn header_value(s: String) -> Result<HeaderValue, ServerFnError> {
        HeaderValue::from_str(&s)
            .map_err(|e| ServerFnError::new(format!("invalid header value: {e}")))
    }

    fn set_cookie(res: &ResponseOptions, name: &str, value: &str) -> Result<(), ServerFnError> {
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

    // English comment: run an async DB future inside sync trait methods safely (tokio multi-thread).
    fn block_on_db<T>(fut: impl std::future::Future<Output = T>) -> T {
        tokio::task::block_in_place(|| Handle::current().block_on(fut))
    }

    fn pool_from_context() -> Result<MySqlPool, AuthError> {
        let st = use_context::<AppState>().ok_or(AuthError::MissingContext)?;
        Ok(st.db.clone())
    }

    // ----------------------------
    // Provider: sid -> (sessions join users) -> User
    // ----------------------------
    struct DbSidProvider;

    impl AuthProvider<User> for DbSidProvider {
        fn user(&self) -> Result<Option<User>, AuthError> {
            let Some(sid) = request_sid() else {
                return Ok(None);
            };

            let pool = pool_from_context()?;

            let out = block_on_db(async move {
                // English comment: fetch user by sid (sessions + users)
                let row_opt = sqlx::query(
                    r#"
                    SELECT u.id AS id, u.username AS username
                    FROM sessions s
                    JOIN users u ON u.id = s.user_id
                    WHERE s.sid = ?
                    LIMIT 1
                    "#,
                )
                .bind(&sid)
                .fetch_optional(&pool)
                .await
                .map_err(|e| AuthError::ProviderFailed(e.to_string()))?;

                let Some(row) = row_opt else {
                    return Ok(None);
                };

                let id: u64 = row
                    .try_get::<u64, _>("id")
                    .map_err(|e| AuthError::ProviderFailed(e.to_string()))?;
                let username: String = row
                    .try_get::<String, _>("username")
                    .map_err(|e| AuthError::ProviderFailed(e.to_string()))?;

                let (roles, perms) = super::build_roles_perms(&username);

                Ok(Some(User {
                    id,
                    username,
                    roles,
                    perms,
                }))
            })?;

            Ok(out)
        }
    }

    // ----------------------------
    // Session: sign_in/out updates DB sessions + cookie
    // ----------------------------
    struct DbCookieSession;

    impl AuthSession<User> for DbCookieSession {
        fn sign_in(&self, user: &User) -> Result<(), AuthError> {
            let pool = pool_from_context()?;
            let res = use_context::<ResponseOptions>().ok_or(AuthError::MissingContext)?;
        
            let sid = Uuid::new_v4().to_string();
            let sid_db = sid.clone(); // ✅ NEW
            let user_id = user.id;
        
            block_on_db(async move {
                sqlx::query(
                    r#"
                    INSERT INTO sessions (sid, user_id, created_at)
                    VALUES (?, ?, CURRENT_TIMESTAMP)
                    "#,
                )
                .bind(&sid_db) // ✅ use sid_db
                .bind(user_id)
                .execute(&pool)
                .await
                .map_err(|e| AuthError::ProviderFailed(e.to_string()))?;
            
                Ok::<(), AuthError>(())
            })?;
        
            set_cookie(&res, "sid", &sid) // ✅ use original sid
                .map_err(|e| AuthError::ProviderFailed(e.to_string()))?;
        
            set_request_sid_for_ssr(Some(sid));
            Ok(())
        }

        fn sign_out(&self) -> Result<(), AuthError> {
            let pool = pool_from_context()?;
            let res = use_context::<ResponseOptions>().ok_or(AuthError::MissingContext)?;

            if let Some(sid) = request_sid() {
                let sid2 = sid.clone();
                block_on_db(async move {
                    sqlx::query("DELETE FROM sessions WHERE sid = ?")
                        .bind(&sid2)
                        .execute(&pool)
                        .await
                        .map_err(|e| AuthError::ProviderFailed(e.to_string()))?;
                    Ok::<(), AuthError>(())
                })?;
            }

            clear_cookie(&res, "sid").map_err(|e| AuthError::ProviderFailed(e.to_string()))?;
            set_request_sid_for_ssr(None);
            Ok(())
        }
    }

    // ----------------------------
    // tetthys-auth accessors (request-scope)
    // ----------------------------
    impl AuthContextAccessor<User> for () {
        fn get() -> Option<&'static AuthContext<User>> {
            CTX_PTR.with(|c| {
                let p = c.get();
                if p.is_null() {
                    None
                } else {
                    Some(unsafe { &*(p as *const AuthContext<User>) })
                }
            })
        }
    }

    impl AuthSessionAccessor<User> for () {
        fn get() -> Option<&'static dyn AuthSession<User>> {
            SESS.with(|s| *s.borrow())
        }
    }

    pub fn install_auth_scope_for_ssr() {
        // English comment: leak per-request; cleared by clear_auth_scope_for_ssr().
        let ctx = AuthContext::new(Box::new(DbSidProvider));
        let leaked_ctx: &'static AuthContext<User> = Box::leak(Box::new(ctx));
        CTX_PTR.with(|c| c.set(leaked_ctx as *const _ as *const ()));

        let sess: &'static dyn AuthSession<User> = Box::leak(Box::new(DbCookieSession));
        SESS.with(|s| *s.borrow_mut() = Some(sess));
    }

    pub fn clear_auth_scope_for_ssr() {
        CTX_PTR.with(|c| c.set(std::ptr::null()));
        SESS.with(|s| *s.borrow_mut() = None);
        set_request_sid_for_ssr(None);
    }

    // ----------------------------
    // Login helper (async, used by server fn)
    // ----------------------------
    pub async fn verify_and_load_user(username: &str, password: &str) -> Result<User, ServerFnError> {
        let st = use_context::<AppState>()
            .ok_or_else(|| ServerFnError::new("missing AppState"))?;

        // English comment:
        // For POC, compare `password_hash` column as plain string.
        // Replace this with argon2/bcrypt verification later.
        let row_opt = sqlx::query(
            r#"
            SELECT id, username, password_hash
            FROM users
            WHERE username = ?
            LIMIT 1
            "#,
        )
        .bind(username)
        .fetch_optional(&st.db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

        let Some(row) = row_opt else {
            return Err(ServerFnError::new("invalid credentials"));
        };

        let id: u64 = row.try_get("id").map_err(|e| ServerFnError::new(e.to_string()))?;
        let uname: String = row
            .try_get("username")
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        let pw: String = row
            .try_get("password_hash")
            .map_err(|e| ServerFnError::new(e.to_string()))?;

        if pw != password {
            return Err(ServerFnError::new("invalid credentials"));
        }

        let (roles, perms) = super::build_roles_perms(&uname);

        Ok(User {
            id,
            username: uname,
            roles,
            perms,
        })
    }
}

#[cfg(feature = "ssr")]
pub use ssr::{clear_auth_scope_for_ssr, install_auth_scope_for_ssr, set_request_sid_for_ssr};

#[cfg(not(feature = "ssr"))]
pub fn set_request_sid_for_ssr(_sid: Option<String>) {}
#[cfg(not(feature = "ssr"))]
pub fn install_auth_scope_for_ssr() {}
#[cfg(not(feature = "ssr"))]
pub fn clear_auth_scope_for_ssr() {}

// ------------------------------------------------------------
// Server Functions (module root): Login/Logout types must be public
// ------------------------------------------------------------

#[server(Login, "/api")]
pub async fn login(username: String, password: String) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let user = ssr::verify_and_load_user(&username, &password).await?;

        // English comment: this triggers DbCookieSession::sign_in (DB insert + cookie set).
        tetthys_auth::auth_sign_in::<User>(&user)
            .map_err(|e| ServerFnError::new(e.to_string()))?;

        Ok(())
    }

    #[cfg(not(feature = "ssr"))]
    {
        let _ = (username, password);
        Err(ServerFnError::new("login called without ssr feature"))
    }
}

#[server(Logout, "/api")]
pub async fn logout() -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        tetthys_auth::auth_sign_out::<User>()
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        Ok(())
    }

    #[cfg(not(feature = "ssr"))]
    {
        Err(ServerFnError::new("logout called without ssr feature"))
    }
}

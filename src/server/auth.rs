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

impl User {
    pub fn demo(username: &str) -> Self {
        let (id, roles) = if username == "admin" {
            (1, vec!["admin".to_string()])
        } else {
            (2, vec!["user".to_string()])
        };

        // English comment: simple demo permissions for POC.
        let perms = vec!["posts.read".to_string(), "posts.write".to_string()];

        Self {
            id,
            username: username.to_string(),
            roles,
            perms,
        }
    }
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

fn check_password(username: &str, password: &str) -> bool {
    (username == "admin" && password == "admin") || (username == "user" && password == "user")
}

#[cfg(feature = "ssr")]
mod ssr {
    use super::*;
    use std::cell::{Cell, RefCell};

    use axum::http::header::{HeaderValue, SET_COOKIE};
    use axum_extra::extract::cookie::Cookie;
    use leptos_axum::ResponseOptions;
    use tetthys_auth::{
        AuthContext, AuthContextAccessor, AuthError, AuthProvider, AuthSession, AuthSessionAccessor,
    };
    use uuid::Uuid;

    use crate::server::state::AppState;

    // English comment:
    // Provider/Session traits are synchronous. We store the request sid in TLS so provider can read it.
    thread_local! {
        static REQ_SID: RefCell<Option<String>> = const { RefCell::new(None) };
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

    // English comment: provider resolves current user by sid -> sessions map.
    struct SidSessionProvider;

    impl AuthProvider<User> for SidSessionProvider {
        fn user(&self) -> Result<Option<User>, AuthError> {
            let state = use_context::<AppState>().ok_or(AuthError::MissingContext)?;

            let Some(sid) = request_sid() else {
                return Ok(None);
            };

            let sessions = state
                .sessions
                .read()
                .map_err(|_| AuthError::ProviderFailed("sessions poisoned".into()))?;

            Ok(sessions.get(&sid).cloned())
        }
    }

    // English comment: session mutator signs in/out by writing sessions and setting cookie.
    struct CookieSession;

    impl AuthSession<User> for CookieSession {
        fn sign_in(&self, user: &User) -> Result<(), AuthError> {
            let state = use_context::<AppState>().ok_or(AuthError::MissingContext)?;
            let res = use_context::<ResponseOptions>().ok_or(AuthError::MissingContext)?;

            let sid = Uuid::new_v4().to_string();

            state
                .sessions
                .write()
                .map_err(|_| AuthError::ProviderFailed("sessions poisoned".into()))?
                .insert(sid.clone(), user.clone());

            set_cookie(&res, "sid", &sid).map_err(|e| AuthError::ProviderFailed(e.to_string()))?;

            // English comment: keep this request scope consistent after sign-in.
            set_request_sid_for_ssr(Some(sid));
            Ok(())
        }

        fn sign_out(&self) -> Result<(), AuthError> {
            let state = use_context::<AppState>().ok_or(AuthError::MissingContext)?;
            let res = use_context::<ResponseOptions>().ok_or(AuthError::MissingContext)?;

            if let Some(sid) = request_sid() {
                state
                    .sessions
                    .write()
                    .map_err(|_| AuthError::ProviderFailed("sessions poisoned".into()))?
                    .remove(&sid);
            }

            clear_cookie(&res, "sid").map_err(|e| AuthError::ProviderFailed(e.to_string()))?;
            set_request_sid_for_ssr(None);
            Ok(())
        }
    }

    // English comment:
    // tetthys-auth helpers call AuthContextAccessor/AuthSessionAccessor to get request-scoped objects.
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
        // English comment: leaked per-request; MUST be cleared by clear_auth_scope_for_ssr().
        let ctx = AuthContext::new(Box::new(SidSessionProvider));
        let leaked_ctx: &'static AuthContext<User> = Box::leak(Box::new(ctx));
        CTX_PTR.with(|c| c.set(leaked_ctx as *const _ as *const ()));

        let sess: &'static dyn AuthSession<User> = Box::leak(Box::new(CookieSession));
        SESS.with(|s| *s.borrow_mut() = Some(sess));
    }

    pub fn clear_auth_scope_for_ssr() {
        CTX_PTR.with(|c| c.set(std::ptr::null()));
        SESS.with(|s| *s.borrow_mut() = None);
        set_request_sid_for_ssr(None);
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

// IMPORTANT: server fns MUST be at module root so generated types (Login/Logout) are accessible to routes.

#[server(Login, "/api")]
pub async fn login(username: String, password: String) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        if !check_password(&username, &password) {
            return Err(ServerFnError::new("invalid credentials"));
        }

        let user = User::demo(&username);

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

// src/main.rs

#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() {
    use axum::{
        body::Body,
        http::Request,
        middleware::{self, Next},
        response::Response,
        Router,
    };
    use axum_extra::extract::cookie::CookieJar;
    use leptos::prelude::*;
    use leptos_axum::{generate_route_list, LeptosRoutes};

    use crud_app::app::{shell, App};
    use crud_app::server::{auth, state::AppState};

    // English comment: load .env for DATABASE_URL (safe in prod too)
    dotenvy::dotenv().ok();

    let conf = get_configuration(None).unwrap();
    let addr = conf.leptos_options.site_addr;
    let leptos_options = conf.leptos_options;

    let routes = generate_route_list(App);

    // English comment: DB-backed shared state.
    let app_state = AppState::new_from_env()
        .await
        .expect("failed to init AppState (DB)");

    // English comment: middleware that installs tetthys-auth request scope (Axum 0.8 style).
    async fn auth_scope_layer(req: Request<Body>, next: Next) -> Response {
        // English comment: parse sid cookie synchronously before hitting handlers.
        let sid: Option<String> = {
            let jar = CookieJar::from_headers(req.headers());
            jar.get("sid").map(|c| c.value().to_string())
        };

        // English comment: install request scope for tetthys-auth (SSR-only exports).
        auth::set_request_sid_for_ssr(sid);
        auth::install_auth_scope_for_ssr();

        // English comment: ensure cleanup at end of request.
        struct Cleanup;
        impl Drop for Cleanup {
            fn drop(&mut self) {
                auth::clear_auth_scope_for_ssr();
            }
        }
        let _cleanup = Cleanup;

        next.run(req).await
    }

    let app = Router::new()
        .leptos_routes_with_context(
            &leptos_options,
            routes,
            move || {
                // English comment: provide AppState to server functions via use_context().
                provide_context(app_state.clone());
            },
            {
                let leptos_options = leptos_options.clone();
                move || shell(leptos_options.clone())
            },
        )
        .fallback(leptos_axum::file_and_error_handler(shell))
        // English comment: wrap all routes with auth scope.
        .layer(middleware::from_fn(auth_scope_layer))
        // English comment: leptos_options is used as Axum state by leptos_axum helpers.
        .with_state(leptos_options);

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app.into_make_service()).await.unwrap();
}

#[cfg(not(feature = "ssr"))]
pub fn main() {}

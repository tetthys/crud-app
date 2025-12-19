#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() {
    use axum::middleware;
    use axum::Router;
    use leptos::prelude::*;
    use leptos_axum::{generate_route_list, LeptosRoutes};

    use crud_app::app::{shell, App};
    use crud_app::server::state::AppState;

    let conf = get_configuration(None).unwrap();
    let addr = conf.leptos_options.site_addr;
    let leptos_options = conf.leptos_options;

    let routes = generate_route_list(App);

    // English comment: in-memory shared state for POC.
    let app_state = AppState::new();

    // English comment: middleware that installs tetthys-auth request scope.
    async fn auth_scope_layer<B>(
        mut req: axum::http::Request<B>,
        next: middleware::Next<B>,
    ) -> axum::response::Response {
        // --- Extract sid from Cookie header (sync) ---
        // English comment: cookie parsing here is synchronous and runs before handlers.
        let sid: Option<String> = {
            use axum_extra::extract::cookie::CookieJar;
            let jar = CookieJar::from_headers(req.headers());
            jar.get("sid").map(|c| c.value().to_string())
        };

        // --- Install request-scope data for tetthys-auth ---
        // English comment: these functions are available only on SSR builds.
        crud_app::server::auth::set_request_sid_for_ssr(sid);
        crud_app::server::auth::install_auth_scope_for_ssr();

        // English comment: ensure cleanup even if handler errors/panics are not expected.
        struct Cleanup;
        impl Drop for Cleanup {
            fn drop(&mut self) {
                crud_app::server::auth::clear_auth_scope_for_ssr();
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
        // ✅ Important: install middleware BEFORE state, so it wraps all routes.
        .layer(middleware::from_fn(auth_scope_layer))
        .with_state(leptos_options);

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app.into_make_service()).await.unwrap();
}

#[cfg(not(feature = "ssr"))]
pub fn main() {}

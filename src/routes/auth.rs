use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use crate::server::auth::{Login, Logout};

#[component]
pub fn LoginPage() -> impl IntoView {
    let nav = use_navigate();

    let login_action = ServerAction::<Login>::new();
    let logout_action = ServerAction::<Logout>::new();

    {
        let nav = nav.clone();
        Effect::new(move |_| {
            if let Some(Ok(())) = login_action.value().get() {
                nav("/posts", Default::default());
            }
        });
    }

    view! {
        <div class="d-flex justify-content-between align-items-center mb-3">
            <h1 class="h3 m-0">"Login"</h1>
            <a class="btn btn-outline-secondary" href="/posts">"Posts"</a>
        </div>

        <div class="card">
            <div class="card-body">
                <ActionForm action=login_action>
                    <div class="mb-3">
                        <label class="form-label">"Username"</label>
                        <input class="form-control" name="username" autocomplete="username"/>
                    </div>

                    <div class="mb-3">
                        <label class="form-label">"Password"</label>
                        <input class="form-control" type="password" name="password" autocomplete="current-password"/>
                    </div>

                    <button class="btn btn-primary" type="submit">"Login"</button>
                </ActionForm>

                {move || {
                    match login_action.value().get() {
                        Some(Err(e)) => Some(view!{
                            <div class="alert alert-danger mt-3 mb-0">{format!("{e}")}</div>
                        }.into_any()),
                        _ => None,
                    }
                }}

                <div class="text-muted mt-3">"POC accounts: admin/admin or user/user"</div>

                <div class="mt-3 d-flex gap-2">
                    <ActionForm action=logout_action>
                        <button class="btn btn-outline-danger btn-sm" type="submit">
                            "Logout"
                        </button>
                    </ActionForm>

                    <a class="btn btn-outline-secondary btn-sm" href="/posts">
                        "Go to Posts"
                    </a>
                </div>

                {move || {
                    match logout_action.value().get() {
                        Some(Err(e)) => Some(view!{
                            <div class="alert alert-warning mt-3 mb-0">{format!("{e}")}</div>
                        }.into_any()),
                        _ => None,
                    }
                }}
            </div>
        </div>
    }
}

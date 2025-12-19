// src/routes/auth.rs
use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use crate::server::auth::{me, Login, Logout};

#[component]
pub fn LoginPage() -> impl IntoView {
    let nav = use_navigate();

    let login_action = ServerAction::<Login>::new();
    let logout_action = ServerAction::<Logout>::new();

    // Resource<T>: in Leptos 0.8, Resource is parameterized by the value type (and an internal codec),
    // not by the source type. Do NOT annotate as Resource<(), T>.
    let me_res = Resource::new(|| (), |_| async move { me().await.unwrap_or(None) });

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

        <Suspense fallback=move || view!{ <div class="text-muted">"Loading..."</div> }>
            {move || {
                let Some(user_opt) = me_res.get() else {
                    return view!{ <div/> }.into_any();
                };

                if let Some(u) = user_opt {
                    return view!{
                        <div class="alert alert-success">
                            {format!("Logged in as: {}", u.username)}
                        </div>

                        <div class="d-flex gap-2">
                            <ActionForm action=logout_action>
                                <button class="btn btn-danger" type="submit">"Logout"</button>
                            </ActionForm>
                            <a class="btn btn-primary" href="/posts">"Go to Posts"</a>
                        </div>
                    }.into_any();
                }

                view!{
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
                                login_action.value().get()
                                    .and_then(|r| r.err())
                                    .map(|e| view!{
                                        <div class="alert alert-danger mt-3 mb-0">{format!("{e}")}</div>
                                    }.into_any())
                            }}

                            <div class="text-muted mt-3">"POC accounts: admin/admin or user/user"</div>
                        </div>
                    </div>
                }.into_any()
            }}
        </Suspense>
    }
}

// src/routes/posts.rs
use leptos::prelude::*;
use leptos_router::hooks::{use_navigate, use_params_map};

use crate::server::auth::me;
use crate::server::posts::{get_post, list_posts, CreatePost, DeletePost, UpdatePost};

#[component]
pub fn PostsIndexPage() -> impl IntoView {
    let nav = use_navigate();

    let me_res = Resource::new(|| (), |_| async move { me().await.unwrap_or(None) });
    let posts_res = Resource::new(|| (), |_| async move { list_posts().await.unwrap_or_default() });

    let delete_action = ServerAction::<DeletePost>::new();

    {
        let posts_res = posts_res.clone();
        Effect::new(move |_| {
            if let Some(Ok(())) = delete_action.value().get() {
                posts_res.refetch();
            }
        });
    }

    view! {
        <div class="d-flex justify-content-between align-items-center mb-3">
            <h1 class="h3 m-0">"Posts"</h1>
            <div class="d-flex gap-2">
                <a class="btn btn-outline-secondary" href="/login">"Login"</a>
                <button class="btn btn-primary" on:click=move |_| nav("/posts/new", Default::default())>
                    "New"
                </button>
            </div>
        </div>

        <Suspense fallback=move || view!{ <div class="text-muted">"Loading..."</div> }>
            {move || {
                let Some(user_opt) = me_res.get() else {
                    return view!{ <div/> }.into_any();
                };

                if user_opt.is_none() {
                    return view!{
                        <div class="alert alert-warning">
                            "Login required. "
                            <a class="alert-link" href="/login">"Go to Login"</a>
                        </div>
                    }.into_any();
                }

                view!{
                    <div class="mb-3">
                        <button class="btn btn-outline-primary btn-sm" on:click=move |_| posts_res.refetch()>
                            "Refresh"
                        </button>
                    </div>

                    <Suspense fallback=move || view!{ <div class="text-muted">"Loading posts..."</div> }>
                        {move || {
                            let Some(posts) = posts_res.get() else {
                                return view!{ <div/> }.into_any();
                            };

                            if posts.is_empty() {
                                return view!{ <div class="alert alert-info">"Empty."</div> }.into_any();
                            }

                            view!{
                                <div class="list-group">
                                    {posts.into_iter().map(|p| {
                                        let id = p.id;
                                        view!{
                                            <div class="list-group-item d-flex justify-content-between align-items-start">
                                                <div class="me-3">
                                                    <div class="fw-semibold">{p.title.clone()}</div>
                                                    <div class="text-muted small">{format!("by {}", p.author)}</div>
                                                </div>

                                                <div class="d-flex gap-2">
                                                    <a class="btn btn-outline-secondary btn-sm" href={format!("/posts/edit/{}", id)}>
                                                        "Edit"
                                                    </a>

                                                    <ActionForm action=delete_action>
                                                        <input type="hidden" name="id" value={id}/>
                                                        <button class="btn btn-outline-danger btn-sm" type="submit">
                                                            "Delete"
                                                        </button>
                                                    </ActionForm>
                                                </div>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            }.into_any()
                        }}
                    </Suspense>
                }.into_any()
            }}
        </Suspense>
    }
}

#[component]
pub fn PostNewPage() -> impl IntoView {
    let nav = use_navigate();

    let me_res = Resource::new(|| (), |_| async move { me().await.unwrap_or(None) });
    let create_action = ServerAction::<CreatePost>::new();

    {
        let nav = nav.clone();
        Effect::new(move |_| {
            if let Some(Ok(_created)) = create_action.value().get() {
                nav("/posts", Default::default());
            }
        });
    }

    view! {
        <div class="d-flex justify-content-between align-items-center mb-3">
            <h1 class="h3 m-0">"New Post"</h1>
            <a class="btn btn-outline-secondary" href="/posts">"Back"</a>
        </div>

        <Suspense fallback=move || view!{ <div class="text-muted">"Loading..."</div> }>
            {move || {
                let Some(user_opt) = me_res.get() else {
                    return view!{ <div/> }.into_any();
                };

                if user_opt.is_none() {
                    return view!{ <a class="btn btn-primary" href="/login">"Login"</a> }.into_any();
                }

                view!{
                    <div class="card">
                        <div class="card-body">
                            <ActionForm action=create_action>
                                <div class="mb-3">
                                    <label class="form-label">"Title"</label>
                                    <input class="form-control" name="title"/>
                                </div>

                                <div class="mb-3">
                                    <label class="form-label">"Body"</label>
                                    <textarea class="form-control" name="body" rows="6"></textarea>
                                </div>

                                <button class="btn btn-primary" type="submit">"Save"</button>
                            </ActionForm>

                            {move || {
                                create_action.value().get()
                                    .and_then(|r| r.err())
                                    .map(|e| view!{
                                        <div class="alert alert-danger mt-3 mb-0">{format!("{e}")}</div>
                                    }.into_any())
                            }}
                        </div>
                    </div>
                }.into_any()
            }}
        </Suspense>
    }
}

#[component]
pub fn PostEditPage() -> impl IntoView {
    let nav = use_navigate();
    let params = use_params_map();

    let me_res = Resource::new(|| (), |_| async move { me().await.unwrap_or(None) });

    let post_id = move || params.get().get("id").and_then(|s| s.parse::<u64>().ok());

    // Keep the Resource output type simple: Option<Post>
    let post_res = Resource::new(post_id, |id| async move {
        match id {
            None => None,
            Some(id) => get_post(id).await.ok(),
        }
    });

    let update_action = ServerAction::<UpdatePost>::new();

    {
        let nav = nav.clone();
        Effect::new(move |_| {
            if let Some(Ok(())) = update_action.value().get() {
                nav("/posts", Default::default());
            }
        });
    }

    view! {
        <div class="d-flex justify-content-between align-items-center mb-3">
            <h1 class="h3 m-0">"Edit Post"</h1>
            <a class="btn btn-outline-secondary" href="/posts">"Back"</a>
        </div>

        <Suspense fallback=move || view!{ <div class="text-muted">"Loading..."</div> }>
            {move || {
                let Some(user_opt) = me_res.get() else {
                    return view!{ <div/> }.into_any();
                };

                if user_opt.is_none() {
                    return view!{ <a class="btn btn-primary" href="/login">"Login"</a> }.into_any();
                }

                view!{
                    <Suspense fallback=move || view!{ <div class="text-muted">"Loading post..."</div> }>
                        {move || {
                            let Some(p_opt) = post_res.get() else {
                                return view!{ <div/> }.into_any();
                            };

                            let Some(p) = p_opt else {
                                return view!{ <div class="alert alert-warning">"Not found."</div> }.into_any();
                            };

                            let id = p.id;

                            view!{
                                <div class="card">
                                    <div class="card-body">
                                        <ActionForm action=update_action>
                                            <input type="hidden" name="id" value={id}/>

                                            <div class="mb-3">
                                                <label class="form-label">"Title"</label>
                                                <input class="form-control" name="title" value={p.title}/>
                                            </div>

                                            <div class="mb-3">
                                                <label class="form-label">"Body"</label>
                                                <textarea class="form-control" name="body" rows="6">{p.body}</textarea>
                                            </div>

                                            <button class="btn btn-primary" type="submit">"Save"</button>
                                        </ActionForm>

                                        {move || {
                                            update_action.value().get()
                                                .and_then(|r| r.err())
                                                .map(|e| view!{
                                                    <div class="alert alert-danger mt-3 mb-0">{format!("{e}")}</div>
                                                }.into_any())
                                        }}
                                    </div>
                                </div>
                            }.into_any()
                        }}
                    </Suspense>
                }.into_any()
            }}
        </Suspense>
    }
}

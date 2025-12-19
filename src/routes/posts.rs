use leptos::prelude::*;
use leptos_router::hooks::{use_navigate, use_params_map};

use crate::server::posts::{
    get_post, list_posts, CreatePost, DeletePost, UpdatePost,
};

#[component]
pub fn PostsIndexPage() -> impl IntoView {
    let nav = use_navigate();

    // English comment: keep Result to render auth errors (unauthorized/forbidden) directly.
    let posts_res = Resource::new(|| (), |_| async move { list_posts().await });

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
                <button
                    class="btn btn-primary"
                    on:click=move |_| nav("/posts/new", Default::default())
                >
                    "New"
                </button>
            </div>
        </div>

        <div class="mb-3">
            <button class="btn btn-outline-primary btn-sm" on:click=move |_| posts_res.refetch()>
                "Refresh"
            </button>
        </div>

        <Suspense fallback=|| view!{ <div class="text-muted">"Loading..."</div> }>
            {move || {
                let Some(result) = posts_res.get() else {
                    return view!{ <div/> }.into_any();
                };

                let posts = match result {
                    Ok(v) => v,
                    Err(e) => {
                        return view!{
                            <div class="alert alert-warning">
                                {format!("{e}")}
                                <div class="mt-2">
                                    <a class="alert-link" href="/login">"Go to Login"</a>
                                </div>
                            </div>
                        }.into_any();
                    }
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
                                        <a
                                            class="btn btn-outline-secondary btn-sm"
                                            href={format!("/posts/edit/{}", id)}
                                        >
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
    }
}

#[component]
pub fn PostNewPage() -> impl IntoView {
    let nav = use_navigate();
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
                    match create_action.value().get() {
                        Some(Err(e)) => Some(view!{
                            <div class="alert alert-danger mt-3 mb-0">
                                {format!("{e}")}
                                <div class="mt-2"><a href="/login">"Go to Login"</a></div>
                            </div>
                        }.into_any()),
                        _ => None,
                    }
                }}
            </div>
        </div>
    }
}

#[component]
pub fn PostEditPage() -> impl IntoView {
    let nav = use_navigate();
    let params = use_params_map();

    let post_id = move || params.get().get("id").and_then(|s| s.parse::<u64>().ok());

    // English comment: keep Result<Post, ServerFnError> to render errors precisely.
    let post_res = Resource::new(post_id, |id| async move {
        match id {
            None => Err(ServerFnError::new("invalid id")),
            Some(id) => get_post(id).await,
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

        <Suspense fallback=|| view!{ <div class="text-muted">"Loading..."</div> }>
            {move || {
                let Some(result) = post_res.get() else {
                    return view!{ <div/> }.into_any();
                };

                let p = match result {
                    Ok(p) => p,
                    Err(e) => {
                        return view!{
                            <div class="alert alert-warning">
                                {format!("{e}")}
                                <div class="mt-2"><a class="alert-link" href="/login">"Go to Login"</a></div>
                            </div>
                        }.into_any();
                    }
                };

                view!{
                    <div class="card">
                        <div class="card-body">
                            <ActionForm action=update_action>
                                <input type="hidden" name="id" value={p.id}/>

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
                                match update_action.value().get() {
                                    Some(Err(e)) => Some(view!{
                                        <div class="alert alert-danger mt-3 mb-0">{format!("{e}")}</div>
                                    }.into_any()),
                                    _ => None,
                                }
                            }}
                        </div>
                    </div>
                }.into_any()
            }}
        </Suspense>
    }
}

use leptos::prelude::*;
use leptos_meta::{provide_meta_context, MetaTags, Title};
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;

use crate::routes::{
    auth::LoginPage,
    posts::{PostEditPage, PostNewPage, PostsIndexPage},
};

pub fn shell(options: LeptosOptions) -> impl IntoView {
    provide_meta_context();

    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>

                <AutoReload options=options.clone() />
                <HydrationScripts options/>
                <MetaTags/>
                <Title text="CRUD POC"/>

                <link
                    rel="stylesheet"
                    href="https://cdn.jsdelivr.net/npm/bootstrap@5.3.3/dist/css/bootstrap.min.css"
                    integrity="sha384-QWTKZyjpPEjISv5WaRU9OFeRpok6YctnYmDr5pNlyT2bRjXh0JMhjY6hW+ALEwIH"
                    crossorigin="anonymous"
                />
                <script
                    src="https://cdn.jsdelivr.net/npm/bootstrap@5.3.3/dist/js/bootstrap.bundle.min.js"
                    integrity="sha384-YvpcrYf0tY3lHB60NNkmXc5s9fDVZLESaAA55NDzOxhy9GkcIdslK1eN7N6jIeHz"
                    crossorigin="anonymous"
                ></script>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    // English comment: meta context is needed for Title/MetaTags when using App directly (SSR/hydrate).
    provide_meta_context();

    view! {
        <Router>
            <main class="container py-4" style="max-width: 760px;">
                <Routes fallback=|| view!{ <div class="alert alert-danger">"Page not found."</div> }.into_view()>
                    <Route path=path!("/") view=PostsIndexPage/>
                    <Route path=path!("/login") view=LoginPage/>
                    <Route path=path!("/posts") view=PostsIndexPage/>
                    <Route path=path!("/posts/new") view=PostNewPage/>
                    <Route path=path!("/posts/edit/:id") view=PostEditPage/>
                </Routes>
            </main>
        </Router>
    }
}

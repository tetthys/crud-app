use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::server::auth::User;
use crate::server::state::AppState;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Post {
    pub id: u64,
    pub title: String,
    pub body: String,
    pub author: String,
}

// English comment: map AuthError into ServerFnError consistently.
fn auth_to_server_err(e: tetthys_auth::AuthError) -> ServerFnError {
    ServerFnError::new(e.to_string())
}

#[server(ListPosts, "/api")]
pub async fn list_posts() -> Result<Vec<Post>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let _user = tetthys_auth::auth_require::<User>().map_err(auth_to_server_err)?;

        let state = use_context::<AppState>().ok_or_else(|| ServerFnError::new("missing AppState"))?;

        let posts = state.posts.read().expect("posts rwlock poisoned");
        let mut v: Vec<Post> = posts.values().cloned().collect();
        v.sort_by_key(|p| p.id);
        Ok(v)
    }

    #[cfg(not(feature = "ssr"))]
    {
        Err(ServerFnError::new("list_posts called without ssr feature"))
    }
}

#[server(GetPost, "/api")]
pub async fn get_post(id: u64) -> Result<Post, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let _user = tetthys_auth::auth_require::<User>().map_err(auth_to_server_err)?;

        let state = use_context::<AppState>().ok_or_else(|| ServerFnError::new("missing AppState"))?;

        let posts = state.posts.read().expect("posts rwlock poisoned");
        posts.get(&id).cloned().ok_or_else(|| ServerFnError::new("not found"))
    }

    #[cfg(not(feature = "ssr"))]
    {
        let _ = id;
        Err(ServerFnError::new("get_post called without ssr feature"))
    }
}

#[server(CreatePost, "/api")]
pub async fn create_post(title: String, body: String) -> Result<Post, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let user = tetthys_auth::auth_require::<User>().map_err(auth_to_server_err)?;

        let state = use_context::<AppState>().ok_or_else(|| ServerFnError::new("missing AppState"))?;

        let id = state.alloc_post_id();
        let post = Post {
            id,
            title,
            body,
            author: user.username,
        };

        let mut posts = state.posts.write().expect("posts rwlock poisoned");
        posts.insert(id, post.clone());

        Ok(post)
    }

    #[cfg(not(feature = "ssr"))]
    {
        let _ = (title, body);
        Err(ServerFnError::new("create_post called without ssr feature"))
    }
}

#[server(UpdatePost, "/api")]
pub async fn update_post(id: u64, title: String, body: String) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let user = tetthys_auth::auth_require::<User>().map_err(auth_to_server_err)?;

        let state = use_context::<AppState>().ok_or_else(|| ServerFnError::new("missing AppState"))?;

        let mut posts = state.posts.write().expect("posts rwlock poisoned");
        let p = posts.get_mut(&id).ok_or_else(|| ServerFnError::new("not found"))?;

        if p.author != user.username {
            return Err(ServerFnError::new("forbidden"));
        }

        p.title = title;
        p.body = body;
        Ok(())
    }

    #[cfg(not(feature = "ssr"))]
    {
        let _ = (id, title, body);
        Err(ServerFnError::new("update_post called without ssr feature"))
    }
}

#[server(DeletePost, "/api")]
pub async fn delete_post(id: u64) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let user = tetthys_auth::auth_require::<User>().map_err(auth_to_server_err)?;

        let state = use_context::<AppState>().ok_or_else(|| ServerFnError::new("missing AppState"))?;

        let mut posts = state.posts.write().expect("posts rwlock poisoned");
        let existing = posts.get(&id).cloned().ok_or_else(|| ServerFnError::new("not found"))?;

        if existing.author != user.username {
            return Err(ServerFnError::new("forbidden"));
        }

        posts.remove(&id);
        Ok(())
    }

    #[cfg(not(feature = "ssr"))]
    {
        let _ = id;
        Err(ServerFnError::new("delete_post called without ssr feature"))
    }
}

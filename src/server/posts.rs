// src/server/posts.rs
use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::server::auth::{me, User};
use crate::server::state::AppState;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Post {
    pub id: u64,
    pub title: String,
    pub body: String,
    pub author: String,
}

fn require_username(user: Option<User>) -> Result<String, ServerFnError> {
    user.map(|u| u.username)
        .ok_or_else(|| ServerFnError::new("unauthorized"))
}

#[server(ListPosts, "/api")]
pub async fn list_posts() -> Result<Vec<Post>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let state = use_context::<AppState>()
            .ok_or_else(|| ServerFnError::new("missing AppState"))?;
        let _username = require_username(me().await?)?;

        let posts = state.posts.read().expect("posts rwlock poisoned");
        let mut v: Vec<Post> = posts.values().cloned().collect();
        v.sort_by_key(|p| p.id);
        return Ok(v);
    }

    #[cfg(not(feature = "ssr"))]
    {
        return Err(ServerFnError::new("list_posts called without ssr feature"));
    }
}

#[server(GetPost, "/api")]
pub async fn get_post(id: u64) -> Result<Post, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let state = use_context::<AppState>()
            .ok_or_else(|| ServerFnError::new("missing AppState"))?;
        let _username = require_username(me().await?)?;

        let posts = state.posts.read().expect("posts rwlock poisoned");
        return posts
            .get(&id)
            .cloned()
            .ok_or_else(|| ServerFnError::new("not found"));
    }

    #[cfg(not(feature = "ssr"))]
    {
        let _ = id;
        return Err(ServerFnError::new("get_post called without ssr feature"));
    }
}

#[server(CreatePost, "/api")]
pub async fn create_post(title: String, body: String) -> Result<Post, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let state = use_context::<AppState>()
            .ok_or_else(|| ServerFnError::new("missing AppState"))?;
        let author = require_username(me().await?)?;

        let id = state.alloc_post_id();
        let post = Post { id, title, body, author };

        let mut posts = state.posts.write().expect("posts rwlock poisoned");
        posts.insert(id, post.clone());

        return Ok(post);
    }

    #[cfg(not(feature = "ssr"))]
    {
        let _ = (title, body);
        return Err(ServerFnError::new("create_post called without ssr feature"));
    }
}

#[server(UpdatePost, "/api")]
pub async fn update_post(id: u64, title: String, body: String) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let state = use_context::<AppState>()
            .ok_or_else(|| ServerFnError::new("missing AppState"))?;
        let username = require_username(me().await?)?;

        let mut posts = state.posts.write().expect("posts rwlock poisoned");
        let p = posts
            .get_mut(&id)
            .ok_or_else(|| ServerFnError::new("not found"))?;

        if p.author != username {
            return Err(ServerFnError::new("forbidden"));
        }

        p.title = title;
        p.body = body;
        return Ok(());
    }

    #[cfg(not(feature = "ssr"))]
    {
        let _ = (id, title, body);
        return Err(ServerFnError::new("update_post called without ssr feature"));
    }
}

#[server(DeletePost, "/api")]
pub async fn delete_post(id: u64) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let state = use_context::<AppState>()
            .ok_or_else(|| ServerFnError::new("missing AppState"))?;
        let username = require_username(me().await?)?;

        let mut posts = state.posts.write().expect("posts rwlock poisoned");
        let existing = posts
            .get(&id)
            .cloned()
            .ok_or_else(|| ServerFnError::new("not found"))?;

        if existing.author != username {
            return Err(ServerFnError::new("forbidden"));
        }

        posts.remove(&id);
        return Ok(());
    }

    #[cfg(not(feature = "ssr"))]
    {
        let _ = id;
        return Err(ServerFnError::new("delete_post called without ssr feature"));
    }
}

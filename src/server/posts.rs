// src/server/posts.rs

use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use sqlx::Row;
use tetthys_auth::{auth_require};

use crate::server::auth::User;
use crate::server::state::AppState;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Post {
    pub id: u64,
    pub title: String,
    pub body: String,
    pub author: String,
}

// ------------------------------------------------------------
// List
// ------------------------------------------------------------

#[server(ListPosts, "/api")]
pub async fn list_posts() -> Result<Vec<Post>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        // English comment: must be authenticated
        let _user: User = auth_require::<User>()
            .map_err(|e| ServerFnError::new(e.to_string()))?;

        let st = use_context::<AppState>()
            .ok_or_else(|| ServerFnError::new("missing AppState"))?;

        let rows = sqlx::query(
            r#"
            SELECT
                p.id,
                p.title,
                p.body,
                u.username AS author
            FROM posts p
            JOIN users u ON u.id = p.author_id
            ORDER BY p.id ASC
            "#,
        )
        .fetch_all(&st.db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

        let posts = rows
            .into_iter()
            .map(|r| Post {
                id: r.get::<u64, _>("id"),
                title: r.get::<String, _>("title"),
                body: r.get::<String, _>("body"),
                author: r.get::<String, _>("author"),
            })
            .collect();

        Ok(posts)
    }

    #[cfg(not(feature = "ssr"))]
    {
        Err(ServerFnError::new("list_posts called without ssr feature"))
    }
}

// ------------------------------------------------------------
// Get one
// ------------------------------------------------------------

#[server(GetPost, "/api")]
pub async fn get_post(id: u64) -> Result<Post, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let _user: User = auth_require::<User>()
            .map_err(|e| ServerFnError::new(e.to_string()))?;

        let st = use_context::<AppState>()
            .ok_or_else(|| ServerFnError::new("missing AppState"))?;

        let row = sqlx::query(
            r#"
            SELECT
                p.id,
                p.title,
                p.body,
                u.username AS author
            FROM posts p
            JOIN users u ON u.id = p.author_id
            WHERE p.id = ?
            LIMIT 1
            "#,
        )
        .bind(id)
        .fetch_optional(&st.db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .ok_or_else(|| ServerFnError::new("not found"))?;

        Ok(Post {
            id: row.get::<u64, _>("id"),
            title: row.get::<String, _>("title"),
            body: row.get::<String, _>("body"),
            author: row.get::<String, _>("author"),
        })
    }

    #[cfg(not(feature = "ssr"))]
    {
        let _ = id;
        Err(ServerFnError::new("get_post called without ssr feature"))
    }
}

// ------------------------------------------------------------
// Create
// ------------------------------------------------------------

#[server(CreatePost, "/api")]
pub async fn create_post(title: String, body: String) -> Result<Post, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let user: User = auth_require::<User>()
            .map_err(|e| ServerFnError::new(e.to_string()))?;

        let st = use_context::<AppState>()
            .ok_or_else(|| ServerFnError::new("missing AppState"))?;

        let result = sqlx::query(
            r#"
            INSERT INTO posts (author_id, title, body, created_at, updated_at)
            VALUES (?, ?, ?, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
            "#,
        )
        .bind(user.id)
        .bind(&title)
        .bind(&body)
        .execute(&st.db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

        let id = result.last_insert_id();

        Ok(Post {
            id,
            title,
            body,
            author: user.username,
        })
    }

    #[cfg(not(feature = "ssr"))]
    {
        let _ = (title, body);
        Err(ServerFnError::new("create_post called without ssr feature"))
    }
}

// ------------------------------------------------------------
// Update
// ------------------------------------------------------------

#[server(UpdatePost, "/api")]
pub async fn update_post(id: u64, title: String, body: String) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let user: User = auth_require::<User>()
            .map_err(|e| ServerFnError::new(e.to_string()))?;

        let st = use_context::<AppState>()
            .ok_or_else(|| ServerFnError::new("missing AppState"))?;

        let res = sqlx::query(
            r#"
            UPDATE posts
            SET title = ?, body = ?, updated_at = CURRENT_TIMESTAMP
            WHERE id = ? AND author_id = ?
            "#,
        )
        .bind(&title)
        .bind(&body)
        .bind(id)
        .bind(user.id)
        .execute(&st.db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

        if res.rows_affected() == 0 {
            return Err(ServerFnError::new("not found or forbidden"));
        }

        Ok(())
    }

    #[cfg(not(feature = "ssr"))]
    {
        let _ = (id, title, body);
        Err(ServerFnError::new("update_post called without ssr feature"))
    }
}

// ------------------------------------------------------------
// Delete
// ------------------------------------------------------------

#[server(DeletePost, "/api")]
pub async fn delete_post(id: u64) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let user: User = auth_require::<User>()
            .map_err(|e| ServerFnError::new(e.to_string()))?;

        let st = use_context::<AppState>()
            .ok_or_else(|| ServerFnError::new("missing AppState"))?;

        let res = sqlx::query(
            r#"
            DELETE FROM posts
            WHERE id = ? AND author_id = ?
            "#,
        )
        .bind(id)
        .bind(user.id)
        .execute(&st.db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

        if res.rows_affected() == 0 {
            return Err(ServerFnError::new("not found or forbidden"));
        }

        Ok(())
    }

    #[cfg(not(feature = "ssr"))]
    {
        let _ = id;
        Err(ServerFnError::new("delete_post called without ssr feature"))
    }
}

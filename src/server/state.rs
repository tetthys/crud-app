// src/server/state.rs
use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};

use super::posts::Post;

#[derive(Clone, Default)]
pub struct AppState {
    // English comment: session id -> username
    pub sessions: Arc<RwLock<HashMap<String, String>>>,
    // English comment: post id -> Post
    pub posts: Arc<RwLock<HashMap<u64, Post>>>,
    // English comment: monotonically increasing id allocator
    pub next_post_id: Arc<Mutex<u64>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            sessions: Arc::new(RwLock::new(HashMap::new())),
            posts: Arc::new(RwLock::new(HashMap::new())),
            next_post_id: Arc::new(Mutex::new(1)),
        }
    }

    pub fn alloc_post_id(&self) -> u64 {
        let mut g = self
            .next_post_id
            .lock()
            .expect("next_post_id mutex poisoned");
        let id = *g;
        *g += 1;
        id
    }
}

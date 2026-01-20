// Minimal type definitions for benchmarking

/// Minimal post reference stored in user timelines (only ID and timestamp)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TinyPost {
    pub post_id: i64,
    pub created_at: i64,
}

impl TinyPost {
    pub fn new(post_id: i64, created_at: i64) -> Self {
        TinyPost {
            post_id,
            created_at,
        }
    }
}

/// Full post data (simplified for benchmarking)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightPost {
    pub post_id: i64,
    pub author_id: i64,
    pub created_at: i64,
    pub in_reply_to_post_id: Option<i64>,
    pub in_reply_to_user_id: Option<i64>,
    pub is_retweet: bool,
    pub is_reply: bool,
    pub source_post_id: Option<i64>,
    pub source_user_id: Option<i64>,
    pub has_video: bool,
    pub conversation_id: Option<i64>,
}

impl LightPost {
    pub fn new_original(post_id: i64, author_id: i64, created_at: i64) -> Self {
        Self {
            post_id,
            author_id,
            created_at,
            in_reply_to_post_id: None,
            in_reply_to_user_id: None,
            is_retweet: false,
            is_reply: false,
            source_post_id: None,
            source_user_id: None,
            has_video: false,
            conversation_id: None,
        }
    }
}

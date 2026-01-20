// Extracted PostStore implementation for benchmarking
// Simplified to remove external dependencies (metrics, logging, async tasks)

use crate::types::{LightPost, TinyPost};
use dashmap::DashMap;
use std::collections::{HashSet, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant};

// Configuration constants
const MAX_TINY_POSTS_PER_USER_SCAN: usize = 100;
const MAX_ORIGINAL_POSTS_PER_AUTHOR: usize = 50;
const MAX_REPLY_POSTS_PER_AUTHOR: usize = 50;

/// A thread-safe store for posts grouped by user ID
#[derive(Clone)]
pub struct PostStore {
    /// Full post data indexed by post_id
    posts: Arc<DashMap<i64, LightPost>>,
    /// Maps user_id to a deque of TinyPost references for original posts
    original_posts_by_user: Arc<DashMap<i64, VecDeque<TinyPost>>>,
    /// Maps user_id to a deque of TinyPost references for replies and retweets
    secondary_posts_by_user: Arc<DashMap<i64, VecDeque<TinyPost>>>,
    /// Request timeout for iteration (0 = no timeout)
    request_timeout: Duration,
}

impl PostStore {
    /// Creates a new empty PostStore
    pub fn new(request_timeout_ms: u64) -> Self {
        PostStore {
            posts: Arc::new(DashMap::new()),
            original_posts_by_user: Arc::new(DashMap::new()),
            secondary_posts_by_user: Arc::new(DashMap::new()),
            request_timeout: Duration::from_millis(request_timeout_ms),
        }
    }

    /// Inserts posts into the post store
    pub fn insert_posts(&self, posts: Vec<LightPost>) {
        for post in posts {
            let post_id = post.post_id;
            let author_id = post.author_id;
            let created_at = post.created_at;
            let is_original = !post.is_reply && !post.is_retweet;

            // Store the full post data
            let old = self.posts.insert(post_id, post);
            if old.is_some() {
                continue; // Already stored
            }

            // Create a TinyPost reference for the timeline
            let tiny_post = TinyPost::new(post_id, created_at);

            // Add to appropriate timeline
            if is_original {
                let mut user_posts_entry = self.original_posts_by_user.entry(author_id).or_default();
                user_posts_entry.push_back(tiny_post);
            } else {
                let mut user_posts_entry = self.secondary_posts_by_user.entry(author_id).or_default();
                user_posts_entry.push_back(tiny_post);
            }
        }
    }

    /// Retrieves all posts from multiple users
    /// THIS IS THE HOT PATH WE'RE BENCHMARKING
    pub fn get_all_posts_by_users(
        &self,
        user_ids: &[i64],
        exclude_tweet_ids: &HashSet<i64>,
        start_time: Instant,
        request_user_id: i64,
    ) -> Vec<LightPost> {
        let following_users_set: HashSet<i64> = user_ids.iter().copied().collect();

        let mut all_posts = self.get_posts_from_map(
            &self.original_posts_by_user,
            user_ids,
            MAX_ORIGINAL_POSTS_PER_AUTHOR,
            exclude_tweet_ids,
            &HashSet::new(),
            start_time,
            request_user_id,
        );

        let secondary_posts = self.get_posts_from_map(
            &self.secondary_posts_by_user,
            user_ids,
            MAX_REPLY_POSTS_PER_AUTHOR,
            exclude_tweet_ids,
            &following_users_set,
            start_time,
            request_user_id,
        );

        all_posts.extend(secondary_posts);
        all_posts
    }

    /// THE CRITICAL BOTTLENECK: Sequential iteration through users
    #[allow(clippy::too_many_arguments)]
    pub fn get_posts_from_map(
        &self,
        posts_map: &Arc<DashMap<i64, VecDeque<TinyPost>>>,
        user_ids: &[i64],
        max_per_user: usize,
        exclude_tweet_ids: &HashSet<i64>,
        following_users: &HashSet<i64>,
        start_time: Instant,
        request_user_id: i64,
    ) -> Vec<LightPost> {
        let mut light_posts = Vec::new();

        // THIS IS THE SEQUENTIAL LOOP WE'LL OPTIMIZE
        for (_i, user_id) in user_ids.iter().enumerate() {
            // Timeout check
            if !self.request_timeout.is_zero() && start_time.elapsed() >= self.request_timeout {
                break;
            }

            if let Some(user_posts_ref) = posts_map.get(user_id) {
                let user_posts = user_posts_ref.value();

                // Start from newest posts (reverse iterator)
                let tiny_posts_iter = user_posts
                    .iter()
                    .rev()
                    .filter(|post| !exclude_tweet_ids.contains(&post.post_id))
                    .take(MAX_TINY_POSTS_PER_USER_SCAN);

                // Lookup full LightPost data
                let light_post_iter = tiny_posts_iter
                    .filter_map(|tiny_post| self.posts.get(&tiny_post.post_id).map(|r| *r.value()));

                // Filter self-retweets
                let light_post_iter = light_post_iter
                    .filter(|post| !(post.is_retweet && post.source_user_id == Some(request_user_id)));

                // Complex reply filtering logic
                let filtered_post_iter = light_post_iter.filter(|post| {
                    if following_users.is_empty() {
                        return true;
                    }
                    post.in_reply_to_post_id.is_none_or(|reply_to_post_id| {
                        if let Some(replied_to_post) = self.posts.get(&reply_to_post_id) {
                            if !replied_to_post.is_retweet && !replied_to_post.is_reply {
                                return true;
                            }

                            return post.conversation_id.is_some_and(|convo_id| {
                                let reply_to_reply_to_original =
                                    replied_to_post.in_reply_to_post_id == Some(convo_id);
                                let reply_to_followed_user = post
                                    .in_reply_to_user_id
                                    .map(|uid| following_users.contains(&uid))
                                    .unwrap_or(false);

                                reply_to_reply_to_original && reply_to_followed_user
                            });
                        }
                        false
                    })
                });

                light_posts.extend(filtered_post_iter.take(max_per_user));
            }
        }

        light_posts
    }
}

impl Default for PostStore {
    fn default() -> Self {
        Self::new(0) // No timeout by default
    }
}

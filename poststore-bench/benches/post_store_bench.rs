use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use poststore_bench::{LightPost, PostStore};
use rand::Rng;
use std::collections::HashSet;
use std::time::Instant;

/// Generate synthetic test data
fn generate_test_data(num_users: usize, posts_per_user: usize) -> (PostStore, Vec<i64>) {
    let store = PostStore::new(5000); // 5 second timeout
    let mut rng = rand::thread_rng();
    let base_time = 1704067200; // 2024-01-01 00:00:00 UTC

    let mut all_posts = Vec::new();
    let mut user_ids = Vec::new();

    for user_idx in 0..num_users {
        let user_id = (user_idx as i64) + 1000;
        user_ids.push(user_id);

        for post_idx in 0..posts_per_user {
            let post_id = (user_idx * posts_per_user + post_idx) as i64;
            let created_at = base_time + (post_idx as i64) * 60; // 1 minute apart

            all_posts.push(LightPost::new_original(post_id, user_id, created_at));
        }
    }

    store.insert_posts(all_posts);
    (store, user_ids)
}

/// Benchmark sequential get_all_posts_by_users
fn bench_get_posts_sequential(c: &mut Criterion) {
    let mut group = c.benchmark_group("get_posts_sequential");

    for num_users in [100, 1_000, 5_000, 10_000] {
        let posts_per_user = 50;
        let (store, user_ids) = generate_test_data(num_users, posts_per_user);
        let exclude_ids = HashSet::new();

        group.throughput(Throughput::Elements(num_users as u64));
        group.bench_with_input(
            BenchmarkId::from_parameter(num_users),
            &num_users,
            |b, _| {
                b.iter(|| {
                    let start = Instant::now();
                    let posts = store.get_all_posts_by_users(
                        black_box(&user_ids),
                        black_box(&exclude_ids),
                        start,
                        12345,
                    );
                    black_box(posts)
                });
            },
        );
    }
    group.finish();
}

/// Benchmark with realistic exclude list
fn bench_get_posts_with_exclusions(c: &mut Criterion) {
    let mut group = c.benchmark_group("get_posts_with_exclusions");

    let num_users = 5_000;
    let posts_per_user = 50;
    let (store, user_ids) = generate_test_data(num_users, posts_per_user);

    // Exclude 20% of posts
    let mut exclude_ids = HashSet::new();
    for i in (0..num_users * posts_per_user).step_by(5) {
        exclude_ids.insert(i as i64);
    }

    group.throughput(Throughput::Elements(num_users as u64));
    group.bench_function("5k_users_20pct_excluded", |b| {
        b.iter(|| {
            let start = Instant::now();
            let posts = store.get_all_posts_by_users(
                black_box(&user_ids),
                black_box(&exclude_ids),
                start,
                12345,
            );
            black_box(posts)
        });
    });

    group.finish();
}

criterion_group!(benches, bench_get_posts_sequential, bench_get_posts_with_exclusions);
criterion_main!(benches);

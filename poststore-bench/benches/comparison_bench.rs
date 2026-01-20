// Comparison benchmark: Sequential vs Parallel implementations

use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use poststore_bench::{LightPost, PostStore, PostStoreParallel};
use rand::Rng;
use std::collections::HashSet;
use std::time::Instant;

/// Generate synthetic test data
fn generate_test_data(num_users: usize, posts_per_user: usize) -> Vec<(i64, Vec<LightPost>)> {
    let mut rng = rand::thread_rng();
    let base_time = 1704067200; // 2024-01-01 00:00:00 UTC

    let mut data = Vec::new();

    for user_idx in 0..num_users {
        let user_id = (user_idx as i64) + 1000;
        let mut posts = Vec::new();

        for post_idx in 0..posts_per_user {
            let post_id = (user_idx * posts_per_user + post_idx) as i64;
            let created_at = base_time + (post_idx as i64) * 60;

            posts.push(LightPost::new_original(post_id, user_id, created_at));
        }

        data.push((user_id, posts));
    }

    data
}

/// Compare sequential vs parallel for different user counts
fn bench_sequential_vs_parallel(c: &mut Criterion) {
    let mut group = c.benchmark_group("sequential_vs_parallel");

    // Test both small (realistic) and large user counts
    for num_users in [100, 200, 300, 500, 1_000, 5_000, 10_000] {
        let posts_per_user = 50;
        let test_data = generate_test_data(num_users, posts_per_user);
        let user_ids: Vec<i64> = test_data.iter().map(|(id, _)| *id).collect();
        let all_posts: Vec<LightPost> = test_data.iter().flat_map(|(_, posts)| posts.clone()).collect();
        let exclude_ids = HashSet::new();

        // Sequential
        let store_seq = PostStore::new(5000);
        store_seq.insert_posts(all_posts.clone());

        group.throughput(Throughput::Elements(num_users as u64));
        group.bench_with_input(
            BenchmarkId::new("sequential", num_users),
            &num_users,
            |b, _| {
                b.iter(|| {
                    let start = Instant::now();
                    let posts = store_seq.get_all_posts_by_users(
                        black_box(&user_ids),
                        black_box(&exclude_ids),
                        start,
                        12345,
                    );
                    black_box(posts)
                });
            },
        );

        // Parallel
        let store_par = PostStoreParallel::new(5000);
        store_par.insert_posts(all_posts);

        group.bench_with_input(
            BenchmarkId::new("parallel", num_users),
            &num_users,
            |b, _| {
                b.iter(|| {
                    let start = Instant::now();
                    let posts = store_par.get_all_posts_by_users(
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

criterion_group!(benches, bench_sequential_vs_parallel);
criterion_main!(benches);

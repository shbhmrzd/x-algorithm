// Benchmark to test performance across different thread pool sizes
// Demonstrates how to control CPU cores for par_iter

use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use poststore_bench::{LightPost, PostStoreParallel};
use std::collections::HashSet;
use std::time::Instant;

/// Generate synthetic test data
fn generate_test_data(num_users: usize, posts_per_user: usize) -> Vec<(i64, Vec<LightPost>)> {
    let base_time = 1704067200;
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

/// Benchmark parallel performance with different thread counts
fn bench_thread_scaling(c: &mut Criterion) {
    let mut group = c.benchmark_group("thread_scaling");

    let num_users = 5_000;
    let posts_per_user = 50;
    let test_data = generate_test_data(num_users, posts_per_user);
    let user_ids: Vec<i64> = test_data.iter().map(|(id, _)| *id).collect();
    let all_posts: Vec<LightPost> = test_data.iter().flat_map(|(_, posts)| posts.clone()).collect();
    let exclude_ids = HashSet::new();

    // Test with different thread counts: 1, 2, 4, 8
    for num_threads in [1, 2, 4, 8] {
        // Create a custom thread pool with specific size
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(num_threads)
            .build()
            .unwrap();

        let store_par = PostStoreParallel::new(5000);
        store_par.insert_posts(all_posts.clone());

        group.throughput(Throughput::Elements(num_users as u64));
        group.bench_with_input(
            BenchmarkId::new("threads", num_threads),
            &num_threads,
            |b, _| {
                b.iter(|| {
                    // Run the parallel query inside the custom thread pool
                    pool.install(|| {
                        let start = Instant::now();
                        let posts = store_par.get_all_posts_by_users(
                            black_box(&user_ids),
                            black_box(&exclude_ids),
                            start,
                            12345,
                        );
                        black_box(posts)
                    })
                });
            },
        );
    }

    group.finish();
}

criterion_group!(benches, bench_thread_scaling);
criterion_main!(benches);

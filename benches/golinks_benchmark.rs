use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use golinks::{db, AppState, GoLinkRequest};
use std::sync::Arc;
use tempfile::NamedTempFile;
use tokio::runtime::Runtime;

fn create_test_state(rt: &Runtime, num_links: usize) -> (AppState, NamedTempFile) {
    let temp_file = NamedTempFile::new().unwrap();
    let db_path = format!("sqlite:{}", temp_file.path().to_string_lossy());

    let state = rt.block_on(async {
        let pool = db::init_db(&db_path)
            .await
            .expect("Failed to create test database");
        let state = AppState::new(pool);

        // Pre-populate with test links
        for i in 0..num_links {
            state
                .create_link(GoLinkRequest {
                    short: format!("link{}", i),
                    url: format!(
                        "https://example{}.com/some/very/long/path/that/simulates/real/urls",
                        i
                    ),
                    is_dynamic: false,
                })
                .await
                .unwrap();
        }

        state
    });

    (state, temp_file)
}

fn benchmark_redirect(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();
    let mut group = c.benchmark_group("redirect");

    for size in [10, 100, 1000].iter() {
        let (state, _temp) = create_test_state(&rt, *size);

        group.bench_with_input(BenchmarkId::from_parameter(size), size, |b, &_size| {
            b.to_async(&rt).iter(|| async {
                // Benchmark successful redirect (link exists)
                let url = state.use_link(black_box("link5")).await.unwrap();
                assert!(url.is_some());
            });
        });
    }

    group.finish();
}

fn benchmark_redirect_not_found(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();
    let mut group = c.benchmark_group("redirect_not_found");

    for size in [10, 100, 1000].iter() {
        let (state, _temp) = create_test_state(&rt, *size);

        group.bench_with_input(BenchmarkId::from_parameter(size), size, |b, &_size| {
            b.to_async(&rt).iter(|| async {
                // Benchmark failed redirect (link doesn't exist)
                let url = state.use_link(black_box("nonexistent")).await.unwrap();
                assert!(url.is_none());
            });
        });
    }

    group.finish();
}

fn benchmark_create_link(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();

    c.bench_function("create_link", |b| {
        // Create a new database for each iteration to avoid conflicts
        b.to_async(&rt).iter_custom(|iters| async move {
            let temp_file = NamedTempFile::new().unwrap();
            let db_path = format!("sqlite:{}", temp_file.path().to_string_lossy());

            let pool = db::init_db(&db_path)
                .await
                .expect("Failed to create test database");
            let state = AppState::new(pool);

            let start = std::time::Instant::now();
            for i in 0..iters {
                state
                    .create_link(GoLinkRequest {
                        short: format!("bench{}", i),
                        url: format!("https://benchmark{}.com", i),
                        is_dynamic: false,
                    })
                    .await
                    .unwrap();
            }
            start.elapsed()
        });
    });
}

fn benchmark_list_links(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();
    let mut group = c.benchmark_group("list_links");

    for size in [10, 100, 1000].iter() {
        let (state, _temp) = create_test_state(&rt, *size);

        group.bench_with_input(BenchmarkId::from_parameter(size), size, |b, &_size| {
            b.to_async(&rt).iter(|| async {
                let links = state.list_links().await.unwrap();
                black_box(links);
            });
        });
    }

    group.finish();
}

fn benchmark_update_link(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();

    c.bench_function("update_link", |b| {
        let (state, _temp) = create_test_state(&rt, 1000);

        b.to_async(&rt).iter(|| async {
            let updated = state
                .update_link(
                    black_box("link500"),
                    GoLinkRequest {
                        short: "link500".to_string(),
                        url: "https://updated.com".to_string(),
                        is_dynamic: false,
                    },
                )
                .await
                .unwrap();
            assert!(updated.is_some());
        });
    });
}

fn benchmark_get_link(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();
    let mut group = c.benchmark_group("get_link");

    for size in [100, 1000].iter() {
        let (state, _temp) = create_test_state(&rt, *size);

        group.bench_with_input(BenchmarkId::from_parameter(size), size, |b, &_size| {
            b.to_async(&rt).iter(|| async {
                // Get a link in the middle of the collection
                let link = state.get_link(black_box("link50")).await.unwrap();
                assert!(link.is_some());
            });
        });
    }

    group.finish();
}

fn benchmark_dynamic_links(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();

    c.bench_function("dynamic_link_redirect", |b| {
        let temp_file = NamedTempFile::new().unwrap();
        let db_path = format!("sqlite:{}", temp_file.path().to_string_lossy());

        let state = rt.block_on(async {
            let pool = db::init_db(&db_path)
                .await
                .expect("Failed to create test database");
            let state = AppState::new(pool);

            // Create a dynamic link with pattern
            state
                .create_link(GoLinkRequest {
                    short: "gh".to_string(),
                    url: "https://github.com/myorg/{*}/issues".to_string(),
                    is_dynamic: true,
                })
                .await
                .unwrap();

            state
        });

        b.to_async(&rt).iter(|| async {
            let url = state
                .use_dynamic_link(black_box("gh/universe"))
                .await
                .unwrap();
            assert_eq!(
                url,
                Some("https://github.com/myorg/universe/issues".to_string())
            );
        });
    });
}

// Note: Concurrent benchmarks are more complex with async SQLite
// SQLite handles concurrency differently than in-memory DashMap
fn benchmark_concurrent_reads(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();

    c.bench_function("concurrent_reads_100_links", |b| {
        let (state, _temp) = create_test_state(&rt, 100);
        let state = Arc::new(state);

        b.to_async(&rt).iter(|| async {
            let mut handles = vec![];

            // Spawn 10 concurrent tasks
            for i in 0..10 {
                let state_clone = Arc::clone(&state);
                let handle = tokio::spawn(async move {
                    let link_name = format!("link{}", i * 10);
                    state_clone.use_link(&link_name).await.unwrap()
                });
                handles.push(handle);
            }

            // Wait for all tasks
            for handle in handles {
                handle.await.unwrap();
            }
        });
    });
}

criterion_group!(
    benches,
    benchmark_redirect,
    benchmark_redirect_not_found,
    benchmark_create_link,
    benchmark_list_links,
    benchmark_update_link,
    benchmark_get_link,
    benchmark_dynamic_links,
    benchmark_concurrent_reads
);
criterion_main!(benches);

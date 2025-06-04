use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use golinks::{AppState, GoLinkRequest};
use std::sync::Arc;
use std::thread;
use tempfile::NamedTempFile;

fn create_test_state(num_links: usize) -> AppState {
    let temp_file = NamedTempFile::new().unwrap();
    let state = AppState::new(temp_file.path().to_string_lossy().to_string());
    
    // Pre-populate with test links
    for i in 0..num_links {
        state.create_link(GoLinkRequest {
            short: format!("link{}", i),
            url: format!("https://example{}.com/some/very/long/path/that/simulates/real/urls", i),
        });
    }
    
    state
}

fn benchmark_redirect(c: &mut Criterion) {
    let mut group = c.benchmark_group("redirect");
    
    for size in [10, 100, 1000, 10000].iter() {
        let state = create_test_state(*size);
        
        group.bench_with_input(BenchmarkId::from_parameter(size), size, |b, &_size| {
            b.iter(|| {
                // Benchmark successful redirect (link exists)
                let url = state.use_link(black_box("link5"));
                assert!(url.is_some());
            });
        });
    }
    
    group.finish();
}

fn benchmark_redirect_not_found(c: &mut Criterion) {
    let mut group = c.benchmark_group("redirect_not_found");
    
    for size in [10, 100, 1000, 10000].iter() {
        let state = create_test_state(*size);
        
        group.bench_with_input(BenchmarkId::from_parameter(size), size, |b, &_size| {
            b.iter(|| {
                // Benchmark failed redirect (link doesn't exist)
                let url = state.use_link(black_box("nonexistent"));
                assert!(url.is_none());
            });
        });
    }
    
    group.finish();
}

fn benchmark_create_link(c: &mut Criterion) {
    c.bench_function("create_link", |b| {
        let temp_file = NamedTempFile::new().unwrap();
        let state = AppState::new(temp_file.path().to_string_lossy().to_string());
        let mut counter = 0;
        
        b.iter(|| {
            state.create_link(GoLinkRequest {
                short: format!("bench{}", counter),
                url: format!("https://benchmark{}.com", counter),
            });
            counter += 1;
        });
    });
}

fn benchmark_list_links(c: &mut Criterion) {
    let mut group = c.benchmark_group("list_links");
    
    for size in [10, 100, 1000].iter() {
        let state = create_test_state(*size);
        
        group.bench_with_input(BenchmarkId::from_parameter(size), size, |b, &_size| {
            b.iter(|| {
                let links = state.list_links();
                black_box(links);
            });
        });
    }
    
    group.finish();
}

fn benchmark_update_link(c: &mut Criterion) {
    c.bench_function("update_link", |b| {
        let state = create_test_state(1000);
        
        b.iter(|| {
            let updated = state.update_link(
                black_box("link500"),
                GoLinkRequest {
                    short: "link500".to_string(),
                    url: "https://updated.com".to_string(),
                }
            );
            assert!(updated.is_some());
        });
    });
}

fn benchmark_concurrent_redirects(c: &mut Criterion) {
    let mut group = c.benchmark_group("concurrent_redirects");
    
    for num_threads in [1, 2, 4, 8, 16].iter() {
        let state = Arc::new(create_test_state(1000));
        
        group.bench_with_input(
            BenchmarkId::from_parameter(num_threads), 
            num_threads, 
            |b, &num_threads| {
                b.iter(|| {
                    let mut handles = vec![];
                    
                    for _ in 0..num_threads {
                        let state_clone = Arc::clone(&state);
                        let handle = thread::spawn(move || {
                            for i in 0..10 {
                                let link = format!("link{}", i * 10);
                                state_clone.use_link(&link);
                            }
                        });
                        handles.push(handle);
                    }
                    
                    for handle in handles {
                        handle.join().unwrap();
                    }
                });
            }
        );
    }
    
    group.finish();
}

fn benchmark_get_link(c: &mut Criterion) {
    let mut group = c.benchmark_group("get_link");
    
    for size in [100, 1000, 10000].iter() {
        let state = create_test_state(*size);
        
        group.bench_with_input(BenchmarkId::from_parameter(size), size, |b, &_size| {
            b.iter(|| {
                // Get a link in the middle of the collection
                let link = state.get_link(black_box("link50"));
                assert!(link.is_some());
            });
        });
    }
    
    group.finish();
}

fn benchmark_persistence(c: &mut Criterion) {
    c.bench_function("save_to_file_1000_links", |b| {
        let temp_file = NamedTempFile::new().unwrap();
        let state = AppState::new(temp_file.path().to_string_lossy().to_string());
        
        // Create 1000 links
        for i in 0..1000 {
            state.create_link(GoLinkRequest {
                short: format!("link{}", i),
                url: format!("https://example{}.com", i),
            });
        }
        
        b.iter(|| {
            state.save_to_file().unwrap();
        });
    });
    
    c.bench_function("load_from_file_1000_links", |b| {
        let temp_file = NamedTempFile::new().unwrap();
        let state = AppState::new(temp_file.path().to_string_lossy().to_string());
        
        // Create and save 1000 links
        for i in 0..1000 {
            state.create_link(GoLinkRequest {
                short: format!("link{}", i),
                url: format!("https://example{}.com", i),
            });
        }
        state.save_to_file().unwrap();
        
        b.iter(|| {
            let new_state = AppState::new(temp_file.path().to_string_lossy().to_string());
            black_box(new_state);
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
    benchmark_concurrent_redirects,
    benchmark_get_link,
    benchmark_persistence
);
criterion_main!(benches);
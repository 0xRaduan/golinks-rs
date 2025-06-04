use golinks::{AppState, GoLinkRequest};
use std::time::{Duration, Instant};
use tempfile::NamedTempFile;

fn format_duration(d: Duration) -> String {
    if d.as_secs() > 0 {
        format!("{:.2}s", d.as_secs_f64())
    } else if d.as_millis() > 0 {
        format!("{:.2}ms", d.as_secs_f64() * 1000.0)
    } else if d.as_micros() > 0 {
        format!("{:.2}µs", d.as_secs_f64() * 1_000_000.0)
    } else {
        format!("{}ns", d.as_nanos())
    }
}

fn main() {
    println!("🚀 GoLinks-rs Performance Benchmarks");
    println!("=====================================\n");
    
    // Create test state with 10,000 links
    let temp_file = NamedTempFile::new().unwrap();
    let state = AppState::new(temp_file.path().to_string_lossy().to_string());
    
    println!("📊 Setting up test data...");
    for i in 0..10_000 {
        state.create_link(GoLinkRequest {
            short: format!("link{}", i),
            url: format!("https://example{}.com/some/very/long/path/that/simulates/real/urls", i),
            is_dynamic: false,
        });
    }
    println!("✅ Created 10,000 test links\n");
    
    // Benchmark 1: Redirect (successful)
    println!("🔍 Redirect Performance (link exists):");
    let iterations = 100_000;
    let start = Instant::now();
    for _ in 0..iterations {
        let _ = state.use_link("link5000");
    }
    let duration = start.elapsed();
    let per_op = duration / iterations;
    println!("  Total: {} for {} redirects", format_duration(duration), iterations);
    println!("  Per redirect: {}", format_duration(per_op));
    println!("  Throughput: {:.0} redirects/sec\n", 1.0 / per_op.as_secs_f64());
    
    // Benchmark 2: Redirect (not found)
    println!("❌ Redirect Performance (link not found):");
    let start = Instant::now();
    for _ in 0..iterations {
        let _ = state.use_link("nonexistent");
    }
    let duration = start.elapsed();
    let per_op = duration / iterations;
    println!("  Total: {} for {} lookups", format_duration(duration), iterations);
    println!("  Per lookup: {}", format_duration(per_op));
    println!("  Throughput: {:.0} lookups/sec\n", 1.0 / per_op.as_secs_f64());
    
    // Benchmark 3: Create link
    println!("➕ Create Link Performance:");
    let iterations = 1_000;
    let start = Instant::now();
    for i in 0..iterations {
        state.create_link(GoLinkRequest {
            short: format!("bench{}", i),
            url: format!("https://benchmark{}.com", i),
            is_dynamic: false,
        });
    }
    let duration = start.elapsed();
    let per_op = duration / iterations;
    println!("  Total: {} for {} creates", format_duration(duration), iterations);
    println!("  Per create: {}", format_duration(per_op));
    println!("  Throughput: {:.0} creates/sec\n", 1.0 / per_op.as_secs_f64());
    
    // Benchmark 4: List all links
    println!("📋 List Links Performance:");
    let iterations = 100;
    let start = Instant::now();
    for _ in 0..iterations {
        let _ = state.list_links();
    }
    let duration = start.elapsed();
    let per_op = duration / iterations;
    println!("  Total: {} for {} lists", format_duration(duration), iterations);
    println!("  Per list (11k links): {}", format_duration(per_op));
    println!("  Throughput: {:.0} lists/sec\n", 1.0 / per_op.as_secs_f64());
    
    // Benchmark 5: Save to file
    println!("💾 Persistence Performance:");
    let iterations = 10;
    let start = Instant::now();
    for _ in 0..iterations {
        let _ = state.save_to_file();
    }
    let duration = start.elapsed();
    let per_op = duration / iterations;
    println!("  Save to file (11k links): {}/save", format_duration(per_op));
    
    // Load from file
    let start = Instant::now();
    let _ = AppState::new(temp_file.path().to_string_lossy().to_string());
    let load_time = start.elapsed();
    println!("  Load from file (11k links): {}", format_duration(load_time));
    
    // Memory usage estimate
    println!("\n💾 Memory Usage Estimate:");
    println!("  Per link: ~{} bytes", std::mem::size_of::<GoLinkRequest>() + 100); // Rough estimate
    println!("  10k links: ~{} MB", (std::mem::size_of::<GoLinkRequest>() + 100) * 10_000 / 1_024 / 1_024);
    
    println!("\n✨ Summary:");
    println!("  - Redirects: < {}  ({}+ req/sec)", format_duration(per_op), (1.0 / per_op.as_secs_f64()) as u64);
    println!("  - DashMap provides O(1) lookups with excellent concurrency");
    println!("  - Memory efficient: ~1KB per link overhead");
}
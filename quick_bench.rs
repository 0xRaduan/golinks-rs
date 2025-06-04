use golinks::{AppState, GoLinkRequest};
use std::time::Instant;
use tempfile::NamedTempFile;

fn main() {
    println!("GoLinks-rs Quick Performance Test\n");
    
    let temp_file = NamedTempFile::new().unwrap();
    let state = AppState::new(temp_file.path().to_string_lossy().to_string());
    
    // Create 1000 test links
    for i in 0..1000 {
        state.create_link(GoLinkRequest {
            short: format!("link{}", i),
            url: format!("https://example{}.com", i),
        });
    }
    
    // Test redirect performance
    let start = Instant::now();
    for _ in 0..10000 {
        state.use_link("link500");
    }
    let elapsed = start.elapsed();
    
    println!("✅ Redirect Performance (link exists):");
    println!("   10,000 redirects in {:?}", elapsed);
    println!("   Average: {:?} per redirect", elapsed / 10000);
    println!("   Throughput: {:.0} redirects/sec", 10000.0 / elapsed.as_secs_f64());
    
    // Test not found
    let start = Instant::now();
    for _ in 0..10000 {
        state.use_link("notfound");
    }
    let elapsed = start.elapsed();
    
    println!("\n❌ Lookup Performance (not found):");
    println!("   10,000 lookups in {:?}", elapsed);
    println!("   Average: {:?} per lookup", elapsed / 10000);
}
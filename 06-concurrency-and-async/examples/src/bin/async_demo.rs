use std::time::{Duration, Instant};
use tokio::time::sleep;

async fn work(name: &str, ms: u64) -> String {
    sleep(Duration::from_millis(ms)).await;
    format!("{name} done in {ms}ms")
}

#[tokio::main]
async fn main() {
    let start = Instant::now();

    // Concurrent — wall clock ~ max(delay), not sum
    let (a, b) = tokio::join!(work("A", 100), work("B", 150));
    println!("{a}");
    println!("{b}");
    println!("elapsed: {:?}", start.elapsed());

    // Spawn tasks
    let h = tokio::spawn(async {
        work("spawned", 50).await
    });
    println!("{}", h.await.unwrap());
}

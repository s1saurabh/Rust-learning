# 06 — Concurrency and Async

## Learning objectives

- Spawn threads and use channels (`mpsc`)
- Share state with `Arc<Mutex<T>>` safely
- Write basic async functions with Tokio
- Map to Java executors, Python asyncio/GIL, Go goroutines, Ruby threads

---

## Concept

**Threads:** OS threads; great for CPU work and simple parallelism.  
**Async:** cooperative tasks on a runtime (Tokio) — excellent for many network connections.

Rust's superpower: **if safe code compiles, it has no data races**.

```rust
// message passing — idiomatic, Go-like
let (tx, rx) = mpsc::channel();
```

```rust
// async — Python-asyncio-like shape, multi-threaded runtime possible
#[tokio::main]
async fn main() {
    let body = reqwest::get(url).await?;
}
```

---

## Comparison table

| Idea | Java | Python | Go | Ruby MRI | Rust |
|------|------|--------|-----|----------|------|
| Threads | yes | yes (GIL) | yes | yes (GVL) | yes |
| Lightweight tasks | virtual threads | asyncio | goroutines | fibers | **async tasks** |
| Channels | BlockingQueue | queue | chan | Queue | **mpsc / flume** |
| Data-race safety | discipline | GIL | discipline | GVL | **compiler** |

---

## Examples

```bash
cd 06-concurrency-and-async/examples
cargo run --bin threads_channels
cargo run --bin async_demo
```

---

## Common pitfalls

1. **Holding `MutexGuard` across `.await`** — deadlock risk; drop guard first or use `tokio::sync::Mutex` carefully.  
2. **Asyncifying everything** — threads are fine for many CLIs.  
3. **Forgetting `move` closures** on threads — ownership must transfer.  
4. **Assuming Ruby-like shared mutability** — need `Arc` + interior mutability / mutex.  
5. **Blocking the async runtime** with heavy CPU or `std::thread::sleep` — use `tokio::time::sleep` / `spawn_blocking`.

---

## Exercises

1. Spawn 4 threads to push numbers into a channel; sum in main.  
2. Share a counter with `Arc<Mutex<u32>>` across threads.  
3. Tokio: join two async sleeps and print total wall time.

Solutions: [`../solutions/06-concurrency/`](../solutions/06-concurrency/)

---

## Try it yourself

Fetch two URLs concurrently with Tokio (add `reqwest`) and print status codes.

---

## Key takeaways

- Prefer channels for ownership transfer between threads.  
- `Arc<Mutex<T>>` is shared mutable state with a seatbelt.  
- Async is for concurrency scale — not mandatory for every program.  
- The type system makes "fearless concurrency" more than a slogan.

**Next:** [../07-smart-pointers-and-memory/README.md](../07-smart-pointers-and-memory/README.md)

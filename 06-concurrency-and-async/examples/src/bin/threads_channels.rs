use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    // --- channels: transfer ownership of messages ---
    let (tx, rx) = mpsc::channel();
    for i in 0..4 {
        let tx = tx.clone();
        thread::spawn(move || {
            tx.send(i * i).unwrap();
        });
    }
    drop(tx); // close when clones are done
    let sum: i32 = rx.iter().sum();
    println!("sum of squares via channel: {sum}");

    // --- shared state: Arc + Mutex ---
    let counter = Arc::new(Mutex::new(0u32));
    let mut handles = vec![];
    for _ in 0..8 {
        let c = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            let mut guard = c.lock().unwrap();
            *guard += 1;
            // guard drops here — lock released
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    println!("counter = {}", *counter.lock().unwrap());

    // tiny sleep demo
    thread::sleep(Duration::from_millis(10));
}

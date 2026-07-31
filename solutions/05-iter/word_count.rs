// rustc solutions/05-iter/word_count.rs && ./word_count

use std::collections::HashMap;

fn word_count(text: &str) -> HashMap<String, usize> {
    let mut m = HashMap::new();
    for w in text.split_whitespace() {
        *m.entry(w.to_string()).or_insert(0) += 1;
    }
    m
}

fn even_squares() -> Vec<i32> {
    (1..=20).filter(|n| n % 2 == 0).map(|n| n * n).collect()
}

fn main() {
    let c = word_count("a b a");
    assert_eq!(c.get("a"), Some(&2));
    assert_eq!(even_squares().first(), Some(&4));
    let sum: i32 = [1, 2, 3].iter().sum();
    assert_eq!(sum, 6);
    println!("05-iter solutions OK");
}

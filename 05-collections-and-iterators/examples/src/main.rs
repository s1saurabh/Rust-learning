use std::collections::{HashMap, HashSet};

fn word_count(text: &str) -> HashMap<String, usize> {
    let mut map = HashMap::new();
    for w in text.split_whitespace() {
        *map.entry(w.to_lowercase()).or_insert(0) += 1;
    }
    map
}

fn main() {
    let mut v = vec![1, 2, 3];
    v.push(4);
    println!("vec: {v:?}");

    // into_iter consumes; map owns i32 here
    let doubled: Vec<i32> = v.into_iter().map(|n| n * 2).collect();
    println!("doubled: {doubled:?}");

    let nums = vec![10, 15, 20, 25, 30];
    let sum: i32 = nums.iter().filter(|n| *n % 2 == 0).sum();
    println!("sum of evens: {sum}");

    let counts = word_count("To be or not to be");
    println!("counts: {counts:?}");

    let mut set = HashSet::from(["ruby", "rust", "go"]);
    set.insert("python");
    println!("has rust? {}", set.contains("rust"));

    // Iterator adapters chain cleanly
    let pipeline: Vec<_> = (1..=10)
        .filter(|n| n % 2 == 0)
        .map(|n| n * n)
        .collect();
    println!("even squares: {pipeline:?}");
}

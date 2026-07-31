// Reference solutions — compile with:
// rustc solutions/01-ownership/exercises.rs && ./exercises

fn total_length(a: &str, b: &str) -> usize {
    a.len() + b.len()
}

// Returning owned data instead of a dangling reference
fn make_greeting(name: &str) -> String {
    format!("Hello, {name}")
}

fn first_word(s: &str) -> &str {
    match s.find(' ') {
        Some(i) => &s[..i],
        None => s,
    }
}

fn main() {
    assert_eq!(total_length("ab", "cde"), 5);
    assert_eq!(make_greeting("Ada"), "Hello, Ada");
    assert_eq!(first_word("fearless concurrency"), "fearless");
    // i32 is Copy (stack, trivial); String owns heap buffer — moving would invalidate
    println!("01-ownership solutions OK");
}

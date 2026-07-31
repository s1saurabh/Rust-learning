// Slices and a gentle lifetime intro.

// The returned &str borrows from `s`. Lifetime is elided:
// fn first_word<'a>(s: &'a str) -> &'a str
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    s
}

// Explicit lifetime when the compiler needs the relationship stated.
fn longer<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() {
        x
    } else {
        y
    }
}

fn main() {
    let sentence = String::from("fearless concurrency");
    let word = first_word(&sentence);
    println!("first word: {word}");

    let a = "short";
    let b = "much longer";
    println!("longer: {}", longer(a, b));

    // Dangling reference — will not compile if uncommented:
    // let r;
    // {
    //     let temp = String::from("nope");
    //     r = first_word(&temp);
    // }
    // println!("{r}");
}

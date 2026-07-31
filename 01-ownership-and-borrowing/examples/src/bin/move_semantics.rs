// Move semantics vs Copy — the heart of ownership.

fn takes_ownership(s: String) {
    println!("got ownership of: {s}");
} // s dropped here

fn makes_copy(n: i32) {
    println!("copied i32: {n}");
} // n dropped (trivial for Copy types)

fn gives_ownership() -> String {
    String::from("yours")
}

fn main() {
    // String lives on the heap; assignment MOVES by default.
    let s1 = String::from("hello");
    let s2 = s1;
    // println!("{s1}"); // ERROR: value borrowed after move
    println!("s2 = {s2}");

    takes_ownership(s2);
    // println!("{s2}"); // ERROR: moved into function

    // i32 implements Copy — bit-for-bit copy, both valid.
    let x = 42;
    let y = x;
    makes_copy(x);
    println!("x still usable: {x}, y: {y}");

    let s3 = gives_ownership();
    println!("received: {s3}");

    // Explicit deep copy when you truly need two owned values.
    let a = String::from("clone me");
    let b = a.clone();
    println!("a={a}, b={b}");
}

// Borrowing: access without taking ownership.

fn calculate_length(s: &String) -> usize {
    s.len()
} // s goes out of scope but does not drop the String — it didn't own it

fn append_world(s: &mut String) {
    s.push_str(" world");
}

fn main() {
    let s = String::from("hello");
    let len = calculate_length(&s);
    println!("'{s}' is {len} chars — still owned by main");

    let mut t = String::from("hello");
    append_world(&mut t);
    println!("{t}");

    // Many immutable borrows are fine:
    let r1 = &t;
    let r2 = &t;
    println!("{r1} / {r2}");

    // Mutable borrow requires exclusive access:
    let r3 = &mut t;
    r3.push('!');
    println!("{r3}");
    // println!("{r1}"); // ERROR if r1 still considered live here

    // Prefer &str in APIs — works for String and string literals.
    print_str("literal");
    print_str(&t);
}

fn print_str(s: &str) {
    println!("slice view: {s}");
}

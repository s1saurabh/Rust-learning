fn main() {
    // Variables
    let x = 5;
    println!("The value of x is: {}", x);

    // Functions
    println!("Result of add: {}", add(2, 3));
}

fn add(a: i32, b: i32) -> i32 {
    a + b
}

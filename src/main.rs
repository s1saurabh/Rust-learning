mod math;
mod utils;

fn main() {
    println!("1 + 2 = {}", math::add(1, 2));
    println!("5 - 3 = {}", math::sub(5, 3));
    let sum = math::add(1, 2);
    let diff = math::sub(5, 3);

    utils::print_result("Sum", sum);
    utils::print_result("Difference", diff);
}

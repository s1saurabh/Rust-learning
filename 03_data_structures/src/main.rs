struct User {
    username: String,
    active: bool,
}

fn main() {
    let user = User { username: String::from("Rustacean"), active: true };
    println!("User: {}", user.username);
}

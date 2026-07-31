#[derive(Debug)]
struct User {
    name: String,
    email: String,
    active: bool,
}

impl User {
    // Associated function — like a static factory (Go: NewUser)
    fn new(name: impl Into<String>, email: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            email: email.into(),
            active: true,
        }
    }

    fn deactivate(&mut self) {
        self.active = false;
    }

    fn summary(&self) -> String {
        format!("{} <{}> active={}", self.name, self.email, self.active)
    }
}

// Tuple struct — useful for newtypes
struct Meters(f64);

fn main() {
    let mut u = User::new("Ada", "ada@example.com");
    println!("{}", u.summary());
    u.deactivate();
    println!("{:?}", u);

    let height = Meters(1.75);
    println!("height meters: {}", height.0);
}

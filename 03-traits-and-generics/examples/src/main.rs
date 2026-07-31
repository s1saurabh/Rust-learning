use std::fmt;

trait Summary {
    fn summarize_author(&self) -> String;

    // default method
    fn summarize(&self) -> String {
        format!("(Read more from {}...)", self.summarize_author())
    }
}

struct Article {
    author: String,
    headline: String,
}

impl Summary for Article {
    fn summarize_author(&self) -> String {
        self.author.clone()
    }

    fn summarize(&self) -> String {
        format!("{} — by {}", self.headline, self.author)
    }
}

struct Tweet {
    username: String,
    content: String,
}

impl Summary for Tweet {
    fn summarize_author(&self) -> String {
        format!("@{}", self.username)
    }
}

// Generic function with trait bound
fn notify(item: &impl Summary) {
    println!("Breaking: {}", item.summarize());
}

// Explicit generic form
fn notify_generic<T: Summary + fmt::Display>(item: &T) {
    println!("Display+Summary: {item}");
}

impl fmt::Display for Article {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.headline)
    }
}

// Associated type example
trait Container {
    type Item;
    fn first(&self) -> Option<&Self::Item>;
}

impl<T> Container for Vec<T> {
    type Item = T;
    fn first(&self) -> Option<&Self::Item> {
        self.get(0)
    }
}

fn main() {
    let a = Article {
        author: "Ada".into(),
        headline: "Notes on engines".into(),
    };
    let t = Tweet {
        username: "grace".into(),
        content: "hello".into(),
    };

    notify(&a);
    notify(&t);
    notify_generic(&a);

    let v = vec![10, 20, 30];
    println!("first: {:?}", Container::first(&v));
}

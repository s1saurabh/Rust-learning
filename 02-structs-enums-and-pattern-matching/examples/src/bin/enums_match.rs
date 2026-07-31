#[derive(Debug)]
enum IpAddr {
    V4(u8, u8, u8, u8),
    V6(String),
}

#[derive(Debug)]
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(u8, u8, u8),
}

impl Message {
    fn describe(&self) -> String {
        match self {
            Message::Quit => "quit".into(),
            Message::Move { x, y } => format!("move to ({x},{y})"),
            Message::Write(text) => format!("write: {text}"),
            Message::ChangeColor(r, g, b) => format!("color #{r:02x}{g:02x}{b:02x}"),
        }
    }
}

fn route(ip: &IpAddr) {
    match ip {
        IpAddr::V4(a, b, c, d) => println!("IPv4 {a}.{b}.{c}.{d}"),
        IpAddr::V6(s) => println!("IPv6 {s}"),
    }
}

fn main() {
    let home = IpAddr::V4(127, 0, 0, 1);
    let loopback = IpAddr::V6("::1".into());
    route(&home);
    route(&loopback);

    let msgs = [
        Message::Write("hello".into()),
        Message::Move { x: 10, y: 20 },
        Message::Quit,
    ];
    for m in &msgs {
        println!("{} ({m:?})", m.describe());
    }

    // if let — when you only care about one variant
    let maybe = Some(3);
    if let Some(n) = maybe {
        println!("got {n}");
    }
}

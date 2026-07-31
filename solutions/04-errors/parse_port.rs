// rustc solutions/04-errors/parse_port.rs && ./parse_port

fn parse_port(s: &str) -> Result<u16, String> {
    s.parse::<u16>().map_err(|e| e.to_string()).and_then(|n| {
        if n == 0 {
            Err("port cannot be 0".into())
        } else {
            Ok(n)
        }
    })
}

fn main() {
    assert_eq!(parse_port("8080").unwrap(), 8080);
    assert!(parse_port("nope").is_err());
    assert!(parse_port("0").is_err());
    println!("04-errors solutions OK");
}

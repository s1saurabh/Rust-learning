use std::fs;
use std::io;
use std::num::ParseIntError;
use std::path::Path;

#[derive(Debug)]
enum AppError {
    Io(io::Error),
    Parse(ParseIntError),
    Message(String),
}

impl From<io::Error> for AppError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<ParseIntError> for AppError {
    fn from(value: ParseIntError) -> Self {
        Self::Parse(value)
    }
}

fn find_user(id: i32) -> Option<&'static str> {
    match id {
        1 => Some("Ada"),
        2 => Some("Grace"),
        _ => None,
    }
}

fn parse_port(s: &str) -> Result<u16, AppError> {
    let n: u16 = s.parse()?; // ParseIntError -> AppError via From
    if n == 0 {
        return Err(AppError::Message("port cannot be 0".into()));
    }
    Ok(n)
}

fn read_first_line(path: &Path) -> Result<String, AppError> {
    let content = fs::read_to_string(path)?;
    content
        .lines()
        .next()
        .map(|s| s.to_string())
        .ok_or_else(|| AppError::Message("empty file".into()))
}

fn main() -> Result<(), AppError> {
    match find_user(1) {
        Some(name) => println!("user: {name}"),
        None => println!("missing user"),
    }

    // Combinators
    let name = find_user(2).unwrap_or("guest");
    println!("unwrap_or => {name}");

    let port = parse_port("8080")?;
    println!("port {port}");

    // Demo file — create, read, cleanup
    let path = Path::new("/tmp/rust_from_scratch_demo.txt");
    fs::write(path, "first\nsecond\n")?;
    let line = read_first_line(path)?;
    println!("first line: {line}");
    let _ = fs::remove_file(path);

    Ok(())
}

use std::env;
use std::fs;
use std::io::{self, BufRead, BufReader};
use std::process;

fn main() {
    let mut args = env::args().skip(1);
    let query = match args.next() {
        Some(q) => q,
        None => {
            eprintln!("usage: grep-lite <query> [file]");
            process::exit(2);
        }
    };

    let result = match args.next() {
        Some(path) => search_file(&query, &path),
        None => search_reader(&query, Box::new(io::stdin().lock())),
    };

    if let Err(e) = result {
        eprintln!("error: {e}");
        process::exit(1);
    }
}

fn search_file(query: &str, path: &str) -> io::Result<()> {
    let file = fs::File::open(path)?;
    search_reader(query, Box::new(BufReader::new(file)))
}

fn search_reader(query: &str, reader: Box<dyn BufRead>) -> io::Result<()> {
    for (idx, line) in reader.lines().enumerate() {
        let line = line?;
        if line.contains(query) {
            println!("{}:{}", idx + 1, line);
        }
    }
    Ok(())
}

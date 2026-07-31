use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

#[derive(Debug, Serialize, Deserialize)]
struct Todo {
    id: u32,
    text: String,
    done: bool,
}

#[derive(Debug, Serialize, Deserialize, Default)]
struct Store {
    items: Vec<Todo>,
}

impl Store {
    fn path() -> PathBuf {
        PathBuf::from("todos.json")
    }

    fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let path = Self::path();
        if !path.exists() {
            return Ok(Self::default());
        }
        let data = fs::read_to_string(path)?;
        Ok(serde_json::from_str(&data)?)
    }

    fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let data = serde_json::to_string_pretty(self)?;
        fs::write(Self::path(), data)?;
        Ok(())
    }

    fn add(&mut self, text: String) -> &Todo {
        let id = self.items.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        self.items.push(Todo {
            id,
            text,
            done: false,
        });
        self.items.last().unwrap()
    }

    fn done(&mut self, id: u32) -> Result<(), String> {
        let item = self
            .items
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or_else(|| format!("todo #{id} not found"))?;
        item.done = true;
        Ok(())
    }

    fn remove(&mut self, id: u32) -> Result<(), String> {
        let before = self.items.len();
        self.items.retain(|t| t.id != id);
        if self.items.len() == before {
            return Err(format!("todo #{id} not found"));
        }
        Ok(())
    }
}

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let cmd = args.next().unwrap_or_else(|| "help".into());
    let mut store = Store::load()?;

    match cmd.as_str() {
        "add" => {
            let text = args.collect::<Vec<_>>().join(" ");
            if text.trim().is_empty() {
                return Err("usage: todo add <text>".into());
            }
            let item_id = {
                let item = store.add(text);
                println!("Added #{}: {}", item.id, item.text);
                item.id
            };
            let _ = item_id;
            store.save()?;
        }
        "list" => {
            for t in &store.items {
                let mark = if t.done { "x" } else { " " };
                println!("[{mark}] {}: {}", t.id, t.text);
            }
        }
        "done" => {
            let id: u32 = args
                .next()
                .ok_or("usage: todo done <id>")?
                .parse()?;
            store.done(id)?;
            store.save()?;
            println!("Completed #{id}");
        }
        "rm" => {
            let id: u32 = args
                .next()
                .ok_or("usage: todo rm <id>")?
                .parse()?;
            store.remove(id)?;
            store.save()?;
            println!("Removed #{id}");
        }
        _ => {
            println!(
                "Usage:\n  todo add <text>\n  todo list\n  todo done <id>\n  todo rm <id>"
            );
        }
    }
    Ok(())
}

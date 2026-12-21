use std::env;
use std::fs;

fn main() {
    let name = env::var("name").unwrap_or_else(|_| "world".to_string());
    println!("Hello, {name}!");

    if let Ok(path) = env::var("DATA_FILE") {
        match fs::read_to_string(&path) {
            Ok(content) => print!("{content}"),
            Err(err) => eprintln!("failed to read {path}: {err}"),
        }
    }
}

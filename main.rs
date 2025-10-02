// main.rs
use std::env;
use std::fs;
use serde_json::Value;
use serde_yaml;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: cargo run <file.json>");
        return;
    }

    let file_path = &args[1];
    let data = match fs::read_to_string(file_path) {
        Ok(content) => content,
        Err(_) => {
            eprintln!("Error: Could not read file '{}'", file_path);
            return;
        }
    };

    let json: Value = match serde_json::from_str(&data) {
        Ok(j) => j,
        Err(_) => {
            eprintln!("Error: Invalid JSON in file '{}'", file_path);
            return;
        }
    };

    let yaml = match serde_yaml::to_string(&json) {
        Ok(y) => y,
        Err(_) => {
            eprintln!("Error: Failed to convert JSON to YAML");
            return;
        }
    };

    println!("{}", yaml);
}

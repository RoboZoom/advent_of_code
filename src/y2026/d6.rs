use crate::utilities::read_lines;
use std::{collections::HashMap, path::Path};


pub fn d6_a(real: bool) {
    let file_name = if real { "d6_real.txt" } else { "d6_test.txt" };
    let file_path: std::path::PathBuf = Path::new("assets/2026").join(file_name);


    // Parse File
    match read_lines(&file_path) {
        Ok(lines) => {
            println!("Success - File Opened.");
            for line in lines.map_while(Result::ok) {
            }
        }
        Err(e) => {
            eprintln!("Failed to open file '{}': {}", file_path.display(), e);
            return;
        }
    }
}

pub fn d6_b(real: bool) {}

fn get_shortest_path(graph: Vec<i32, i32>) {
    
}
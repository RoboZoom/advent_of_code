use crate::utilities::read_lines;
use std::{collections::HashMap, path::Path};

pub fn d1_a(real: bool) {
    let file_name = if real { "d1_real.txt" } else { "d1_test.txt" };

    let file_path = Path::new("assets/2026").join(file_name);
    let mut num_counter = HashMap::new();

    // Parse File
    match read_lines(&file_path) {
        Ok(lines) => {
            for line in lines.map_while(Result::ok) {
                let count = num_counter.entry(line).or_insert(0);
                *count += 1;
            }
        }
        Err(e) => {
            eprintln!("Failed to open file '{}': {}", file_path.display(), e);
            return;
        }
    }

    // Get Three Top numbers
    let mut v: Vec<(String, i32)> = Vec::new();
    for _i in 0..3 {
        v.push((String::from("-1"), -1));
    }

    let top_three =
        num_counter
            .iter()
            .fold(v, |mut acc: Vec<(String, i32)>, item: (&String, &i32)| {
                let x = *item.1;
                if acc[0].1 < x {
                    acc[0] = (item.0.clone(), x);
                    acc.sort_by_key(|a| a.1);
                    // print_acc(&acc);
                }
                acc
            });

    let result: i32 = top_three
        .iter()
        .map(|a| a.0.parse::<i32>().expect("Not a valid number."))
        .product();

    println!("Day 1 Result - {result}")
}

pub fn d1_b(real: bool) {
    let file_name = if real { "d1_real.txt" } else { "d1_test.txt" };

    let file_path = Path::new("assets/2026").join(file_name);
    let mut num_counter = HashMap::new();

    // Parse File
    match read_lines(&file_path) {
        Ok(lines) => {
            for line in lines.map_while(Result::ok) {
                let count = num_counter.entry(line).or_insert(0);
                *count += 1;
            }
        }
        Err(e) => {
            eprintln!("Failed to open file '{}': {}", file_path.display(), e);
            return;
        }
    }

    // Get Three Lowest numbers
    let mut v: Vec<(String, i32)> = Vec::new();
    for _i in 0..3 {
        v.push((String::from("-1"), 1000));
    }

    let top_three =
        num_counter
            .iter()
            .fold(v, |mut acc: Vec<(String, i32)>, item: (&String, &i32)| {
                let x = *item.1;
                if acc[2].1 > x {
                    acc[2] = (item.0.clone(), x);
                    acc.sort_by_key(|a| a.1);
                    // print_acc(&acc);
                }
                acc
            });

    let result: i32 = top_three
        .iter()
        .map(|a| a.0.parse::<i32>().expect("Not a valid number."))
        .product();

    println!("Day 1 Result (Part II) - {result}")
}

fn print_acc(v: &Vec<(String, i32)>) {
    println!("\n**********");
    for a in v {
        println!("{} | {}", a.0, a.1)
    }
}

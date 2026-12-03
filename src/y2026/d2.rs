use crate::utilities::read_lines;
use std::{cmp::Ordering, collections::HashMap, path::Path};

pub fn d2_a(real: bool) {
    let file_name = if real { "d2_real.txt" } else { "d2_test.txt" };

    let file_path = Path::new("assets/2026").join(file_name);

    let mut instructions: Vec<char> = Vec::new();

    // Parse File
    match read_lines(&file_path) {
        Ok(lines) => {
            println!("Success - File Opened.");
            for line in lines.map_while(Result::ok) {
                //There should only be 1 line in this case.
                instructions = line.to_ascii_lowercase().chars().collect();
            }
        }
        Err(e) => {
            eprintln!("Failed to open file '{}': {}", file_path.display(), e);
            return;
        }
    }
    let init_value = ('r', 0);

    let result = instructions
        .iter()
        .fold(init_value, |acc, letter| {
            let prior_letter = acc.0;

            let final_distance = acc.1 + color_distance(prior_letter, *letter);
            (*letter, final_distance)
        })
        .1;

    println!("Day 2 Result (Part I) - {result}")
}

pub fn d2_b(real: bool) {
    let file_name = if real { "d2_real.txt" } else { "d2_test.txt" };

    let file_path = Path::new("assets/2026").join(file_name);

    let mut instructions: Vec<char> = Vec::new();

    // Parse File
    match read_lines(&file_path) {
        Ok(lines) => {
            println!("Success - File Opened.");
            for line in lines.map_while(Result::ok) {
                //There should only be 1 line in this case.
                instructions = std::iter::once('r')
                    .chain(line.to_ascii_lowercase().chars())
                    .collect()
            }
        }
        Err(e) => {
            eprintln!("Failed to open file '{}': {}", file_path.display(), e);
            return;
        }
    }

    let mut color_hash =
        HashMap::from([('r', 0), ('o', 0), ('y', 0), ('g', 0), ('b', 0), ('v', 0)]);
    for i in instructions {
        color_hash.entry(i).and_modify(|a| *a += 1);
    }

    let result = String::from("rvbgyo").chars().fold(0, |acc, c| {
        let p: i32 = color_hash[&c];
        if p <= 0 {
            acc
        } else {
            let prod = (p - 1) * 6;

            let x = acc + prod + get_step(c, &color_hash);
            println!("Char: {} - {}", c, x);
            x
        }
    });

    println!("Day 2 Result (Part II) - {result}")
}

fn get_step(starting_color: char, h: &HashMap<char, i32>) -> i32 {
    let color_order: Vec<char> = String::from("rvbgyo").chars().collect();
    let mut flag = false;
    let mut step = 6;
    for c in color_order {
        if flag {
            step -= 1;
            let x: i32 = h[&c];
            if x > 0 {
                return step;
            }
        }
        if c == starting_color {
            flag = true;
        }
    }
    0
}

fn color_distance(start: char, end: char) -> i32 {
    //ROYGBV
    let s_num = char_to_number(start);
    let e_num = char_to_number(end);
    let r = match s_num.cmp(&e_num) {
        Ordering::Equal => 6,
        Ordering::Greater => 6 - (s_num - e_num),
        Ordering::Less => e_num - s_num,
    };
    // println!("Color Distance: ({}, {}) -> {}", start, end, r);
    r
}

fn char_to_number(color: char) -> i32 {
    //ROYGBV
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => -1,
    }
}

fn print_acc(v: &Vec<(String, i32)>) {
    println!("\n**********");
    for a in v {
        println!("{} | {}", a.0, a.1)
    }
}

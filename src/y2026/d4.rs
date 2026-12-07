use crate::utilities::read_lines;
use std::{collections::HashMap, path::Path};

pub fn d4_a(real: bool) {
    let file_name = if real { "d4_real.txt" } else { "d4_test.txt" };
    let file_path: std::path::PathBuf = Path::new("assets/2026").join(file_name);
    let mut barcodes: Vec<Vec<char>> = Vec::new();

    // Parse File
    match read_lines(&file_path) {
        Ok(lines) => {
            println!("Success - File Opened.");
            for line in lines.map_while(Result::ok) {
                barcodes.push(line.chars().collect());
            }
        }
        Err(e) => {
            eprintln!("Failed to open file '{}': {}", file_path.display(), e);
            return;
        }
    }

    let sum: i32 = barcodes.iter().map(get_min_match).sum();

    println!("Day 4 Result (Part I) - {sum}")
}

pub fn d4_b(real: bool) {
    let file_name = if real { "d4_real.txt" } else { "d4_test.txt" };
    let file_path: std::path::PathBuf = Path::new("assets/2026").join(file_name);
    let mut barcodes: Vec<String> = Vec::new();
    

    // Parse File
    match read_lines(&file_path) {
        Ok(lines) => {
            println!("Success - File Opened.");
            for line in lines.map_while(Result::ok) {
                barcodes.push(line);
            }
        }
        Err(e) => {
            eprintln!("Failed to open file '{}': {}", file_path.display(), e);
            return;
        }
    }

    let giant_barcode: Vec<char> = barcodes.concat().chars().collect();

    let sum: i32 = get_min_match(&giant_barcode);

    println!("Day 4 Result (Part II) - {sum}")
}

fn get_min_match(code: &Vec<char>) -> i32 {
    let code_len = code.len();
    println!("Code Length: {}",code_len);

    // Can be made more efficient putting in the below for loop and building the template on demand.
    let templates: Vec<Vec<i32>> = (1..code_len+1)
        .map(|index| make_pattern_vec(&(code_len as i32 +1, (index as i32))))
        .collect();

    for (index, t) in templates.iter().enumerate() {
        // let template: String = t.iter().map(|n| n.to_string()).collect();
        // println!("Index: {index}...{template} (Length: {code_len}");

        if check_code_by_template(code, t) {
            let result: i32 = (index as i32) + 1;
            let c: String = code.iter().collect();
            // println!("Line Result: {c} -> {result}");

            return result;
        }
    }
    let c: String = code.iter().collect();
    panic!("Panic! Code failed: {c}");
    // return -1;
}

fn check_code_by_template(code: &Vec<char>, t: &Vec<i32>) -> bool {
    // let mut new_template: Vec<(char, i32)> = t.iter().map(|a| (&'?', a)).collect();
    let mut t_hash: HashMap<i32, char> = HashMap::new();
    let code_length = code.len();

    for index in 0..code_length {
        let template_value = t[index];
        let pattern_value = *t_hash.entry(template_value).or_insert('?');
        let code_value = code[index];
        if pattern_value == code_value || code_value == '?' {
            // println!("Pattern: {pattern_value} == {code_value}");
            continue;
        } else if pattern_value == '?' {
            // println!("Pattern: {pattern_value} != {code_value} ----> Question mark Logic");
            t_hash.entry(template_value).and_modify(|x| *x = code_value);
        } else {
            // println!("Pattern: {pattern_value} != {code_value}");
            return false;
        }
    }

    true
}

fn make_pattern_vec(&(l, pattern_length): &(i32, i32)) -> Vec<i32> {
    (0..l).map(|index| (index + 1) % pattern_length).collect()
}

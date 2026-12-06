use crate::utilities::read_lines;
use std::path::Path;

pub fn d3_a(real: bool) {
    let file_name = if real { "d3_real.txt" } else { "d3_test.txt" };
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

    let sum = 0;

    println!("Day 3 Result (Part I) - {sum}")
}

pub fn d3_b(real: bool) {
    // let file_name = if real { "d3_real.txt" } else { "d3_test.txt" };
    // let file_path = Path::new("assets/2026").join(file_name);
    // let mut coord_vector: VecDeque<(i32, i32)> = VecDeque::new();

    // // Parse File
    // match read_lines(&file_path) {
    //     Ok(lines) => {
    //         println!("Success - File Opened.");
    //         for (y, line) in lines.map_while(Result::ok).enumerate() {
    //             for (x, c) in line.chars().enumerate() {
    //                 if c == '#' {
    //                     coord_vector.push_back((x as i32, y as i32));
    //                 }
    //             }
    //         }
    //     }
    //     Err(e) => {
    //         eprintln!("Failed to open file '{}': {}", file_path.display(), e);
    //         return;
    //     }
    // }

    // let mut count = 0;
    // while let Some((tx, ty)) = coord_vector.pop_front() {
    //     let filtered_vector = coord_vector.iter().rev();

    //     for &(x, y) in filtered_vector {
    //         let (oc_1, oc_2) = get_other_corners(&(tx, ty), &(x, y));

    //         if coord_vector.contains(&oc_1) && coord_vector.contains(&oc_2) {
    //             count += 1;
    //             // println!("+")
    //         }
    //     }
    // }

    // println!("Day 3 Result (Part II) - {count}")
}

fn get_min_match(code: &Vec<char>) {
    let ones: Vec<i32> = vec![0; 8];
    let twos = vec![0, 1, 0, 1, 0, 1, 0, 1];
    let threes = vec![0, 1, 2, 0, 1, 2, 0, 1];
    let fours = vec![0, 1, 2, 3, 0, 1, 2, 3];
    let fives = vec![0, 1, 2, 3, 4, 0, 1, 2];
    let sixes = vec![0, 1, 2, 3, 4, 5, 0, 1];
    let sevens = vec![0, 1, 2, 3, 4, 5, 6, 0];
    let eights = vec![0, 1, 2, 3, 4, 5, 6, 7];

    let templates = vec![ones, twos, threes, fours, fives, sixes, sevens, eights];

    for t in templates {}

    for c in code {}
}

fn check_code_by_template(code: &Vec<char>, t: Vec<i32>) {
    for (index, c) in code.iter().enumerate() {}
}

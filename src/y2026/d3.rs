use crate::utilities::read_lines;
use std::{collections::VecDeque, path::Path};

pub fn d3_a(real: bool) {
    let file_name = if real { "d3_real.txt" } else { "d3_test.txt" };
    let file_path = Path::new("assets/2026").join(file_name);
    let mut coord_vector: VecDeque<(i32, i32)> = VecDeque::new();

    // Parse File
    match read_lines(&file_path) {
        Ok(lines) => {
            println!("Success - File Opened.");
            for (y, line) in lines.map_while(Result::ok).enumerate() {
                for (x, c) in line.chars().enumerate() {
                    if c == '#' {
                        coord_vector.push_back((x as i32, y as i32));
                    }
                }
            }
        }
        Err(e) => {
            eprintln!("Failed to open file '{}': {}", file_path.display(), e);
            return;
        }
    }

    let mut count = 0;
    while let Some((tx, ty)) = coord_vector.pop_front() {
        let filtered_vector = coord_vector
            .iter()
            .rev()
            .filter(|&&(x, y)| tx != x && ty != y && makes_square(&(tx, ty), &(x, y)));

        // println!("*****({tx},{ty})*****");

        for &(x, y) in filtered_vector {
            // println!("({x},{y})");
            let oc_1 = (tx, y);
            let oc_2 = (x, ty);

            if coord_vector.contains(&oc_1) && coord_vector.contains(&oc_2) {
                count += 1;
                // println!("+")
            }
        }
    }

    println!("Day 3 Result (Part I) - {count}")
}

fn makes_square(&(ax, ay): &(i32, i32), &(bx, by): &(i32, i32)) -> bool {
    (ax - bx).abs() == (ay - by).abs()
}

pub fn d3_b(real: bool) {
    let file_name = if real { "d3_real.txt" } else { "d3_test.txt" };
    let file_path = Path::new("assets/2026").join(file_name);
    let mut coord_vector: VecDeque<(i32, i32)> = VecDeque::new();

    // Parse File
    match read_lines(&file_path) {
        Ok(lines) => {
            println!("Success - File Opened.");
            for (y, line) in lines.map_while(Result::ok).enumerate() {
                for (x, c) in line.chars().enumerate() {
                    if c == '#' {
                        coord_vector.push_back((x as i32, y as i32));
                    }
                }
            }
        }
        Err(e) => {
            eprintln!("Failed to open file '{}': {}", file_path.display(), e);
            return;
        }
    }

    let mut count = 0;
    while let Some((tx, ty)) = coord_vector.pop_front() {
        let filtered_vector = coord_vector.iter().rev();

        for &(x, y) in filtered_vector {
            let (oc_1, oc_2) = get_other_corners(&(tx, ty), &(x, y));

            if coord_vector.contains(&oc_1) && coord_vector.contains(&oc_2) {
                count += 1;
                // println!("+")
            }
        }
    }

    println!("Day 3 Result (Part II) - {count}")
}

fn get_other_corners(&(ax, ay): &(i32, i32), &(bx, by): &(i32, i32)) -> ((i32, i32), (i32, i32)) {
    let g = bx - ax;
    let h = by - ay;

    let cx = bx - h;
    let cy = by + g;

    let dx = cx - g;
    let dy = cy - h;

    ((cx, cy), (dx, dy))
}

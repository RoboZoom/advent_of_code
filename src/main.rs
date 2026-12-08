use std::time::Instant;

pub mod utilities;
mod y2026;

fn main() {
    println!("\nAdvent of Code Hub");
    println!("\nProblems to improve on: ");
    println!("--Day 3 (Part II) - 4.5s Elapsed Time");
    println!("--Day 4 (Part II) - 3s Elapsed Time");
    println!("\n**********\n");

    let start = Instant::now();
    y2026::d5::d5_a(false);
    // y2026::d5::d5_b(true);

    let duration = start.elapsed();
    println!("\nTime Elapsed: {:?}", duration);
}

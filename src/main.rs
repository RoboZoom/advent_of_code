use std::time::Instant;

pub mod utilities;
mod y2026;

fn main() {
    println!("\nAdvent of Code Hub");
    let start = Instant::now();
    // y2026::d1::d1_a(true);
    y2026::d1::d1_b(true);

    let duration = start.elapsed();
    println!("\nTime Elapsed: {:?}", duration);
}

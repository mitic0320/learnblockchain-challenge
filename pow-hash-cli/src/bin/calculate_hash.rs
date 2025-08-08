// This file contains the function to calculate the hash with a prefix of four zeros.

use std::time::Instant;

use pow_hash_cli::calculate_hash_with_prefix;


pub fn main() {
    let prefix = "Mitic";
    let start = Instant::now();
    let (input, hashed_string) = calculate_hash_with_prefix(prefix, 4);
    let duration = start.elapsed();
    println!("Spend time: {}ms\nHash input: {}\nHash output: {}", duration.as_millis(), input, hashed_string);

    // Mitic19268
    // 00004fcff8a41b90a8f1369fad8beef8d69fc71e0daeb691f3132e11dd4b9fa3
    let start = Instant::now();
    let (input, hashed_string) = calculate_hash_with_prefix(prefix, 5);
    let duration = start.elapsed();
    println!("Spend time: {}ms\nHash input: {}\nHash output: {}", duration.as_millis(), input, hashed_string);
    // Mitic3213124
    // 00000dea7f4615c67efc6074dcad7e6341134f430e4bd8906abafac0ac8dcae2
}


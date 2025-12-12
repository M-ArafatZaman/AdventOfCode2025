use std::env;
use std::fs;

// Reads the string file from inputs/ and returns the string content
// Example run command: cargo run --bin day01 sample
pub fn read_input(day: u32) -> String {
    let args: Vec<String> = env::args().collect();
    let is_sample = args.contains(&"sample".to_string());
    let path = if is_sample {
        format!("inputs/day{:02}_sample.txt", day)
    } else {
        format!("inputs/day{:02}.txt", day)
    };
    let contents = fs::read_to_string(path);
    match contents {
        Ok(contents) => contents,
        Err(e) => panic!("Error reading input file: {}", e),
    }
}

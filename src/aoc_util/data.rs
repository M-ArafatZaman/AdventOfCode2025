use std::fs;

// Reads the string file from inputs/ and returns the string content
pub fn read_input(day: u32) -> String {
    let path = format!("inputs/day{:02}.txt", day);
    let contents = fs::read_to_string(path);
    match contents {
        Ok(contents) => contents,
        Err(e) => panic!("Error reading input file: {}", e),
    }
}

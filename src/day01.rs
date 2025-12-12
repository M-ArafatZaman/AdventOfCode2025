mod aoc_util;

fn part1(input: String) -> i32 {
    let mut zero_count = 0;
    input
        .lines()
        .filter(|x| !x.is_empty())
        .fold(50, |acc, line| {
            let (dial, num) = line.split_at(1);
            let val = match dial {
                "R" => num.parse::<i32>().unwrap(),
                "L" => -num.parse::<i32>().unwrap(),
                _ => 0,
            };
            
            let new_acc = ((acc + val % 100) + 100) % 100;

            if new_acc == 0 {
                zero_count += 1;
            }

            new_acc
        });
    zero_count
}

fn main() {
    let input = aoc_util::data::read_input(1);
    println!("Part 1: {}", part1(input));
}

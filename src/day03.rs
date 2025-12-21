mod aoc_util;

fn solve(input: String) -> u32 {
    let nums: Vec<_> = input.lines().into_iter()
        .map(|x| 
            x.chars()
                .map(|y| y.to_digit(10).unwrap())
                .collect::<Vec<_>>()
        )
        .collect();

    let part1: u32 = nums.iter()
        .map(|x| {
            let a = *x[..x.len() - 1].iter().max().unwrap();
            let a_idx = x[..x.len() - 1].iter().position(|&r| r == a).unwrap();
            let b = *x[a_idx + 1..].iter().max().unwrap();
            
            (a * 10) + b
        })
        .sum();
 
    part1
}

fn main() {
    let input = aoc_util::data::read_input(3);
    let part1 = solve(input);
    println!("Part 1: {}", part1);
}
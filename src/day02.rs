mod aoc_util;

fn solve(input: String) -> u128 {
    let ids: Vec<_> = input.split(",")
        .map(|x| x.split("-").collect::<Vec<_>>())
        .map(|x| (x[0].parse::<i64>().unwrap(), x[1].parse::<i64>().unwrap()))
        .flat_map(|x| (x.0..=x.1).collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let part1: u128 = ids.iter()
        .map(|x| x.to_string())
        .filter(|x| x.len() % 2 == 0)
        .filter(|x| x[..x.len() / 2] == x[x.len() / 2..])
        .map(|x| x.parse::<u128>().unwrap())
        .sum();
    
    part1
}

fn main() {
    let input = aoc_util::data::read_input(2);
    println!("Part 1 {}", solve(input.clone()));
}
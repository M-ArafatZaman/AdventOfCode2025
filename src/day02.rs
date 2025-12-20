mod aoc_util;

fn part2_predicate<'a>(num: &'a String) -> bool {
    return (1..num.len()).into_iter()
        .filter(|x| num.len() % x == 0)
        .any(|x| num[..x].repeat(num.len() / x) == *num);
}

fn solve(input: String) -> (u128, u128) {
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

    let part2: u128 = ids.iter()
        .map(|x| x.to_string())
        .filter(part2_predicate)
        .map(|x| x.parse::<u128>().unwrap())
        .sum();
    
    (part1, part2)
}

fn main() {
    let input = aoc_util::data::read_input(2);
    let (part1, part2) = solve(input.clone());
    println!("Part 1 {}", part1);
    println!("Part 2 {}", part2);
}
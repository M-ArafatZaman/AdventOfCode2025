mod aoc_util;

fn largest_kth_subsequence(nums: &[u32], k: usize) -> Vec<u128> {
    let mut stack: Vec<u128> = Vec::new();
    let mut to_remove = nums.len() - k;

    nums.iter().for_each(|digit| {
        while to_remove > 0
            && !stack.is_empty()
            && *stack.last().unwrap() < *digit as u128
        {
            stack.pop();
            to_remove -= 1;
        }
        stack.push(*digit as u128);
    });

    stack.truncate(k);
    stack
}

fn sum_of_kth_largest_subsequences(nums: &Vec<Vec<u32>>, k: usize) -> u128 {
    nums.iter()
        .map(|x| largest_kth_subsequence(x, k))
        .map(|x| x.iter()
            .map(|y| y.to_string())
            .collect::<Vec<_>>()
            .join(""))
        .map(|x| x.parse::<u128>().unwrap())
        .sum()
}

fn solve(input: String) -> (u128, u128) {
    let nums: Vec<_> = input.lines().into_iter()
        .map(|x| 
            x.chars()
                .map(|y| y.to_digit(10).unwrap())
                .collect::<Vec<_>>()
        )
        .collect();
 
    (sum_of_kth_largest_subsequences(&nums, 2), sum_of_kth_largest_subsequences(&nums, 12))
}

fn main() {
    let input = aoc_util::data::read_input(3);
    let (part1, part2) = solve(input);
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
}
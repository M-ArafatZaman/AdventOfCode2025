mod aoc_util;

fn get_zero_encounter(acc: i32, val: i32) -> i32 {
    let mut zero_encounter = 0;
    if val < 0 {
        zero_encounter += val / -100;
        let rem = val % -100;
        if acc != 0 && acc + rem <= 0 {
            zero_encounter += 1;
        }
    } else if val > 0 {
        zero_encounter += val / 100;
        let rem = val % 100;
        if acc + rem >= 100 {
            zero_encounter += 1;
        }
    }
    zero_encounter
}

fn solve(input: String) -> (i32, i32) {
    let mut zero_count = 0;
    let mut zero_encounter = 0;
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

            let new_acc = (((acc + val) % 100) + 100) % 100;

            // Part 1
            if new_acc == 0 {
                zero_count += 1;
            }
            // Part 2
            zero_encounter += get_zero_encounter(acc, val);

            new_acc
        });
    (zero_count, zero_encounter)
}

fn main() {
    let input = aoc_util::data::read_input(1);
    let (part1, part2) = solve(input);
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2); // 2494 too low, 6195 too high 
}

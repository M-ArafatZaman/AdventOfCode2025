mod aoc_util;

fn solve(input: String) -> usize {
    let grid: Vec<Vec<char>> = input
        .lines()
        .map(|line| line.trim().chars().collect())
        .collect();

    let part1 = grid.clone().iter()
        .enumerate()
        .flat_map(|(r, row)|
            row.iter()
                .enumerate()
                .map({
                    let value = grid.clone();
                    move |(c, _)|
                    (value[r][c] == '@')
                        .then(||
                            (-1..=1)
                                .flat_map(|dr| (-1..=1).map(move |dc| (dr, dc)))
                                .filter(|&(dr, dc)| !(dr == 0 && dc == 0))
                                .filter(|&(dr, dc)| {
                                    let nr = r as i32 + dr;
                                    let nc = c as i32 + dc;
                                    nr >= 0 && nr < value.len() as i32 && nc >= 0 && nc < row.len() as i32
                                })
                                .fold(0, |mut acc, (dr, dc)| {
                                    if value[((r as i32)+dr) as usize][((c as i32)+dc) as usize] == '@' {
                                        acc += 1;
                                    }
                                    acc
                                })
                        )
                        .unwrap_or(-1)
                    
                })
        )
        .filter(|count| *count >= 0 && *count < 4)
        .count();
        
    part1
}

fn main() {
    let input = aoc_util::data::read_input(4);
    let part1 = solve(input);
    println!("Part 1: {}", part1);
}
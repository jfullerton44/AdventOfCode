// Template for a new day. new-day.ps1 copies this to src/bin/dayNN.rs.

const DAY: u8 = 0;

fn main() {
    let input = aoc2026::input(DAY);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(_input: &str) -> i64 {
    0
}

fn part2(_input: &str) -> i64 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    // Replace the expected values with the answers given for the example.
    #[test]
    fn part1_example() {
        assert_eq!(part1(&aoc2026::read(DAY, true)), 0);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&aoc2026::read(DAY, true)), 0);
    }
}

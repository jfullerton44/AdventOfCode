const DAY: u8 = 1;

fn main() {
    // Opens and reads inputs/day01.txt (or inputs/day01-example.txt when run with -e).
    let input = aoc2026::input(DAY);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> i64 {
    let answer = 0;

    // `lines()` yields each line as a &str with the newline already removed.
    for line in input.lines() {
        // TODO: use `line` to build up the answer.
        let _ = line;
    }

    answer
}

fn part2(input: &str) -> i64 {
    let answer = 0;

    for line in input.lines() {
        // TODO: use `line` to build up the answer.
        let _ = line;
    }

    answer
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

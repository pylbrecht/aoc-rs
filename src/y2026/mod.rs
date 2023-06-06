pub mod day01;

pub fn solve(day: u8, input: &str) -> Option<(String, String)> {
    match day {
        1 => Some((
            day01::part1(input).to_string(),
            day01::part2(input).to_string(),
        )),
        _ => None,
    }
}

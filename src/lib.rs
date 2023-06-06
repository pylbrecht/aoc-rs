pub mod y2026;

pub fn solve(year: u16, day: u8, input: &str) -> Option<(String, String)> {
    match year {
        2026 => y2026::solve(day, input),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solve_returns_none_for_unknown_year_or_day() {
        let input = "";

        let results = [solve(1999, 1, input), solve(2026, 26, input)];

        assert_eq!(results, [None, None]);
    }
}

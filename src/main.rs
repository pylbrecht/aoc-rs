use std::{env, fs, path::Path, process::ExitCode};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    let (Some(year), Some(day)) = (
        args.get(1).and_then(|s| s.parse::<u16>().ok()),
        args.get(2).and_then(|s| s.parse::<u8>().ok()),
    ) else {
        eprintln!("usage: {} <year> <day>", args[0]);
        return ExitCode::FAILURE;
    };

    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("input")
        .join(year.to_string())
        .join(format!("day{day:02}.txt"));
    let input = match fs::read_to_string(&path) {
        Ok(input) => input,
        Err(err) => {
            eprintln!("cannot read {}: {err}", path.display());
            return ExitCode::FAILURE;
        }
    };

    let Some((part1, part2)) = aoc_rs::solve(year, day, &input) else {
        eprintln!("no solution for {year} day {day}");
        return ExitCode::FAILURE;
    };

    println!("part 1: {part1}");
    println!("part 2: {part2}");
    ExitCode::SUCCESS
}

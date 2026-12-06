use std::{collections::HashMap, fmt::Display};

pub fn part1(input: &str) -> impl Display {
    let ids: Vec<usize> = input
        .split('\n')
        .filter(|id| !id.is_empty())
        .map(|id| id.parse().unwrap())
        .collect();
    let top: Vec<usize> = most_common(&ids).collect();
    top[..3].iter().product::<usize>()
}

pub fn part2(input: &str) -> impl Display {
    let ids: Vec<usize> = input
        .split('\n')
        .filter(|id| !id.is_empty())
        .map(|id| id.parse().unwrap())
        .collect();
    let top: Vec<usize> = most_common(&ids).collect();
    top[top.len() - 3..].iter().product::<usize>()
}

fn most_common(input: &[usize]) -> impl Iterator<Item = usize> {
    let mut counter = HashMap::new();

    for id in input {
        *counter.entry(*id).or_insert(0) += 1;
    }

    let mut pairs: Vec<(usize, i32)> = counter.into_iter().collect();
    pairs.sort_by_key(|&(_, count)| std::cmp::Reverse(count));

    pairs.into_iter().map(|(id, _)| id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_most_common() {
        let input = [
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];
        let top: Vec<usize> = most_common(&input).collect();
        assert_eq!(top[..3].iter().product::<usize>(), 186276);
    }
}

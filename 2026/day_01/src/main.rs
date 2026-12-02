use std::cmp::Reverse;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn get_lines(file_name: &str) -> Vec<i32> {
    let file = File::open(file_name).unwrap();
    let reader = BufReader::new(file);
    reader
        .lines()
        .map(|x| x.unwrap().parse().unwrap())
        .collect()
}

fn part_1(lines: &Vec<i32>) -> i32 {
    let mut totals: HashMap<i32, usize> = HashMap::new();

    for num in lines {
        *totals.entry(*num).or_insert(0) += 1;
    }

    let mut pairs: Vec<(i32, usize)> = totals.into_iter().collect();
    pairs.sort_by_key(|(_, v)| Reverse(*v));

    pairs[0].0 * pairs[1].0 * pairs[2].0
}
fn part_2(lines: &Vec<i32>) -> i32 {
    let mut totals: HashMap<i32, usize> = HashMap::new();

    for num in lines {
        *totals.entry(*num).or_insert(0) += 1;
    }

    let mut pairs: Vec<(i32, usize)> = totals.into_iter().collect();
    pairs.sort_by_key(|(_, v)| *v);

    pairs[0].0 * pairs[1].0 * pairs[2].0
}

fn main() {
    let lines: Vec<i32> = get_lines("input.txt");
    let result_1 = part_1(&lines);
    println!("Part 1 {result_1:?}");

    let result_2 = part_2(&lines);
    println!("Part 2 {result_2:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let lines: Vec<i32> = vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];
        let total = part_1(&lines);
        assert_eq!(total, 186276);
    }
}

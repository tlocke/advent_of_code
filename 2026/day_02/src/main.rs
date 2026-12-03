use std::collections::HashMap;
use std::fs;

fn get_lines(file_name: &str) -> Vec<char> {
    let contents = fs::read_to_string(file_name).unwrap();
    contents.trim().chars().collect()
}

fn part_1(lines: &Vec<char>) -> usize {
    let mut iter = ['r', 'o', 'y', 'g', 'b', 'v']
        .into_iter()
        .cycle()
        .enumerate();
    let mut distance: usize = 0;
    for c in lines {
        for (i, w) in iter.by_ref() {
            if &w == c {
                distance = i;
                break;
            }
        }
    }
    distance
}

fn part_2(lines: &Vec<char>) -> usize {
    let cycle: Vec<char> = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let mut distance: usize = 0;
    let mut points: HashMap<char, usize> = HashMap::new();
    let mut cur = 'r';

    for c in lines {
        *points.entry(*c).or_insert(0) += 1;
    }

    while points.values().sum::<usize>() > 0 {
        let idx_cur = cycle.iter().position(|x| x == &cur).unwrap();
        let merit: Vec<char> = cycle[0..=idx_cur]
            .iter()
            .rev()
            .chain(cycle[(idx_cur + 1)..cycle.len()].iter().rev())
            .copied()
            .collect();
        for (i, c) in merit.iter().enumerate() {
            if points.contains_key(c) {
                let num_left = points[c];
                if num_left > 0 {
                    distance += cycle.len() - i;
                    cur = *c;
                    *points.get_mut(c).unwrap() -= 1;
                    break;
                }
            }
        }
    }
    distance
}
fn main() {
    let lines: Vec<char> = get_lines("input.txt");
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
        let lines = vec!['a'];
        let result = part_1(&lines);
        assert_eq!(result, 186276);
    }
}

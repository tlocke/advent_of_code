use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;
use std::{collections::HashMap, collections::HashSet};

fn get_lines(file_name: &str) -> Vec<String> {
    let file = File::open(file_name).unwrap();
    let reader = BufReader::new(file);
    reader.lines().map_while(Result::ok).collect()
}

fn get_map(lines: &Vec<String>) -> HashMap<usize, HashSet<usize>> {
    let mut map: HashMap<usize, HashSet<usize>> = HashMap::new();
    for line in lines {
        let (a, b) = line.split_once('-').unwrap();
        let k: usize = a.parse().unwrap();
        let v: HashSet<usize> = b.split(',').map(|x| x.parse().unwrap()).collect();
        let light_set = map.entry(k).or_default();
        light_set.extend(&v);
        for light in v.iter() {
            let light_set = map.entry(*light).or_default();
            light_set.insert(k);
        }
    }
    map
}

fn part_1(map: &HashMap<usize, HashSet<usize>>) -> usize {
    let mut new_map = map.clone();
    while new_map.len() > 1 {
        let to_remove: HashMap<usize, HashSet<usize>> = new_map
            .iter()
            .filter_map(|(k, v)| (v.len() < 4).then_some((*k, v.clone())))
            .collect();
        for (k, v) in to_remove.iter() {
            for light in v {
                let lights = new_map.get_mut(light).unwrap();
                lights.remove(k);
            }
        }
        for k in to_remove.keys() {
            new_map.remove(k);
        }
        let length = new_map.len();
        println!("len new map {length:?}");
    }
    *new_map.keys().next().unwrap()
}

fn main() {
    let lines: Vec<String> = get_lines("input.txt");
    let map: HashMap<usize, HashSet<usize>> = get_map(&lines);
    let result_1 = part_1(&map);
    println!("Part 1 {result_1:?}");
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn test_get_map() {
        let lines: Vec<String> = vec![
            "7-8".to_string(),
            "6-9,8".to_string(),
            "1-4,6".to_string(),
            "5-7,6,2".to_string(),
            "9-2,4".to_string(),
            "3-1".to_string(),
            "8-3".to_string(),
        ];
        let map: HashMap<usize, HashSet<usize>> = get_map(&lines);
        let expected_map: HashMap<usize, HashSet<usize>> = HashMap::from([
            (1, HashSet::from([4, 6, 3])),
            (2, HashSet::from([5, 9])),
            (3, HashSet::from([1, 8])),
            (4, HashSet::from([1, 9])),
            (5, HashSet::from([7, 6, 2])),
            (6, HashSet::from([9, 8, 5, 1])),
            (7, HashSet::from([8, 5])),
            (8, HashSet::from([3, 6, 7])),
            (9, HashSet::from([2, 4, 6])),
        ]);
        assert_eq!(map, expected_map);
    }

    #[test]
    fn test_part_1_small() {
        let map: HashMap<usize, HashSet<usize>> = HashMap::from([
            (1, HashSet::from([4, 6, 3])),
            (2, HashSet::from([5, 9])),
            (3, HashSet::from([1, 8])),
            (4, HashSet::from([1, 9])),
            (5, HashSet::from([7, 6, 2])),
            (6, HashSet::from([9, 8, 5, 1])),
            (7, HashSet::from([8, 5])),
            (8, HashSet::from([3, 6, 7])),
            (9, HashSet::from([2, 4, 6])),
        ]);
        let result = part_1(&map);
        assert_eq!(result, 6);
    }
    #[test]
    fn test_part_1_big() {
        let map: HashMap<usize, HashSet<usize>> = HashMap::from([
            (1, HashSet::from([2, 6, 7])),
            (2, HashSet::from([1, 3, 7])),
            (3, HashSet::from([2, 8, 4])),
            (4, HashSet::from([3, 9, 5])),
            (5, HashSet::from([4, 10])),
            (6, HashSet::from([1, 7, 11])),
            (7, HashSet::from([2, 6, 8, 12])),
            (8, HashSet::from([3, 7, 9, 13])),
            (9, HashSet::from([4, 8, 10, 14])),
            (10, HashSet::from([5, 9, 15])),
            (11, HashSet::from([6, 12, 16])),
            (12, HashSet::from([7, 11, 13, 17])),
            (13, HashSet::from([8, 12, 14, 18])),
            (14, HashSet::from([9, 13, 15, 19])),
            (15, HashSet::from([10, 14, 20])),
            (16, HashSet::from([11, 17, 21])),
            (17, HashSet::from([12, 16, 18, 22])),
            (18, HashSet::from([13, 17, 19, 23])),
            (19, HashSet::from([14, 18, 20])),
            (20, HashSet::from([15, 19, 25])),
            (21, HashSet::from([16, 22])),
            (22, HashSet::from([21, 17, 23])),
            (23, HashSet::from([18, 22, 24])),
            (24, HashSet::from([19, 23, 25])),
            (25, HashSet::from([20, 24])),
        ]);
        let result = part_1(&map);
        assert_eq!(result, 6);
    }
}

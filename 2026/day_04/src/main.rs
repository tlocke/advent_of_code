use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

fn get_barcodes(file_name: &str) -> Vec<Vec<char>> {
    let file = File::open(file_name).unwrap();
    let reader = BufReader::new(file);
    let mut barcodes: Vec<Vec<char>> = Vec::new();
    for line in reader.lines() {
        let row: Vec<char> = line.unwrap().chars().collect();
        barcodes.push(row);
    }
    barcodes
}

fn possible_patterns(base: &[char]) -> Vec<Vec<char>> {
    let mut patterns: Vec<Vec<char>> = vec![vec![]];

    for c in base {
        let mut new_patterns: Vec<Vec<char>> = Vec::new();
        for pattern in &patterns {
            if *c == '?' {
                for colour in ['r', 'o', 'y', 'g', 'b', 'v'] {
                    let mut new_pattern: Vec<char> = pattern.clone();
                    new_pattern.push(colour);
                    new_patterns.push(new_pattern);
                }
            } else {
                let mut new_pattern: Vec<char> = pattern.clone();
                new_pattern.push(*c);
                new_patterns.push(new_pattern);
            }
        }
        patterns = new_patterns;
    }
    patterns
}

fn process_barcode(barcode: &[char]) -> usize {
    let mut result = 0;
    'outer: for i in 1..=barcode.len() {
        result = i;
        let base = &barcode[..i];
        for pattern in possible_patterns(base) {
            let cand_barcode: Vec<char> = pattern
                .iter()
                .cycle()
                .copied()
                .take(barcode.len())
                .collect();
            let matching: bool = barcode
                .iter()
                .zip(cand_barcode.iter())
                .all(|(x, y)| *x == '?' || x == y);
            if matching {
                break 'outer;
            }
        }
    }
    result
}
fn part_2(barcode: &[char]) -> usize {
    let mut result = 0;
    'outer: for i in 1..=barcode.len() {
        let mut heads: Vec<Vec<char>> = Vec::new();
        result = i;
        let base: Vec<char> = barcode[..i].to_vec();
        heads.push(base);
        while let Some(cand) = heads.pop() {
            let matching: bool = barcode
                .iter()
                .zip(cand.iter().cycle())
                .all(|(x, y)| *x == '?' || *y == '?' || x == y);
            if matching {
                match cand.iter().position(|x| *x == '?') {
                    Some(pos) => {
                        for colour in ['r', 'o', 'y', 'g', 'b', 'v'] {
                            let mut new_cand = cand.clone();
                            new_cand[pos] = colour;
                            heads.push(new_cand);
                        }
                    }
                    None => break 'outer,
                }
            }
        }
    }
    result
}

fn part_1(barcodes: &[Vec<char>]) -> usize {
    let mut result: usize = 0;
    for barcode in barcodes {
        result += process_barcode(barcode);
    }
    result
}

fn main() {
    let barcodes: Vec<Vec<char>> = get_barcodes("input.txt");
    let result_1 = part_1(&barcodes);
    println!("Part 1 {result_1:?}");

    let barcode: Vec<char> = barcodes.into_iter().flatten().collect();
    let result_2 = part_2(&barcode);
    println!("Part 2 {result_2:?}");
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_possible_patterns() {
        let base: Vec<char> = vec!['r'];
        let result = possible_patterns(&base);
        let expected: Vec<Vec<char>> = vec![vec!['r']];
        assert_eq!(result, expected);
    }

    #[test]
    fn test_process_barcode() {
        let barcode: Vec<char> = vec!['r', 'g', 'b', 'r', 'g', 'b', 'r', 'g', 'b', 'r'];
        let result = process_barcode(&barcode);
        assert_eq!(result, 3);
    }

    #[test]
    fn test_part_1() {
        let barcodes: Vec<Vec<char>> = vec![vec!['r', 'g', 'b', 'r', 'g', 'b', 'r', 'g', 'b', 'r']];
        let result = part_1(&barcodes);
        assert_eq!(result, 3);
    }
}

use std::cmp::min;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

fn get_grid(file_name: &str) -> Vec<Vec<bool>> {
    let file = File::open(file_name).unwrap();
    let reader = BufReader::new(file);
    let mut grid: Vec<Vec<bool>> = Vec::new();
    for line in reader.lines() {
        let row: Vec<bool> = line.unwrap().chars().map(|c| c == '#').collect();
        grid.push(row);
    }
    grid
}

fn part_1(grid: &[Vec<bool>]) -> usize {
    let mut num_squares: usize = 0;
    for (y, row) in grid[..grid.len() - 1].iter().enumerate() {
        for (x, is_tree) in row[..row.len() - 1].iter().enumerate() {
            if *is_tree {
                for side in 1..min(grid.len() - y, row.len() - x) {
                    if grid[y + side][x] && grid[y + side][x + side] && grid[y][x + side] {
                        num_squares += 1;
                    }
                }
            }
        }
    }
    num_squares
}

fn part_2(grid: &[Vec<bool>]) -> usize {
    let mut num_squares: usize = 0;
    for (y, row) in grid[..grid.len() - 1].iter().enumerate() {
        for x in 0..(row.len() - 1) {
            for side in 1..min(grid.len() - y, row.len() - x) {
                for rot in 0..side {
                    if grid[y][x + rot]
                        && grid[y + side - rot][x]
                        && grid[y + side][x + side - rot]
                        && grid[y + rot][x + side]
                    {
                        num_squares += 1;
                    }
                }
            }
        }
    }
    num_squares
}
fn main() {
    let grid: Vec<Vec<bool>> = get_grid("input.txt");
    let result_1 = part_1(&grid);
    println!("Part 1 {result_1:?}");

    let result_2 = part_2(&grid);
    println!("Part 2 {result_2:?}");
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let grid: Vec<Vec<bool>> = vec![
            vec![true, false, false, false, true],
            vec![false, false, false, false, false],
            vec![false, false, false, false, false],
            vec![false, false, false, false, false],
            vec![true, false, false, false, true],
        ];
        let total = part_1(&grid);
        assert_eq!(total, 1);
    }
}

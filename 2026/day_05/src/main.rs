use std::{collections::HashSet, fs};

use itertools::Itertools;
#[derive(Debug, Eq, Hash, PartialEq)]
enum Button {
    Num(u32),
    MultNum(u32),
    DivNum(u32),
    ReplaceChar(char, char),
    Oct,
    Bksp,
}

fn get_buttons(file_name: &str) -> HashSet<Button> {
    let s: String = fs::read_to_string(file_name).unwrap();
    let mut buttons: HashSet<Button> = HashSet::new();
    for tok in s.split_whitespace() {
        let tok_chars: Vec<char> = tok
            .strip_prefix('[')
            .and_then(|r| r.strip_suffix(']'))
            .unwrap()
            .chars()
            .collect();
        let button: Button = match tok_chars.as_slice() {
            [a @ '0'..='9'] => Button::Num(a.to_digit(10).unwrap()),
            ['*', a @ '0'..='9'] => Button::MultNum(a.to_digit(10).unwrap()),
            ['/', a @ '0'..='9'] => Button::DivNum(a.to_digit(10).unwrap()),
            [a @ '0'..='9', '-', '>', b @ '0'..='9'] => Button::ReplaceChar(*a, *b),
            ['o', 'c', 't'] => Button::Oct,
            ['b', 'k', 's', 'p'] => Button::Bksp,
            _ => panic!("Unrecognized button chars"),
        };
        buttons.insert(button);
    }
    buttons
}

fn next_state(state: &Vec<char>, button: &Button) -> Vec<char> {
    match button {
        Button::Num(a) => match state.as_slice() {
            ['0'] => vec![char::from_digit(*a, 10).unwrap()],
            _ => {
                let mut new_state: Vec<char> = state.clone();
                new_state.push(char::from_digit(*a, 10).unwrap());
                new_state
            }
        },
        Button::MultNum(a) => {
            let s: String = state.iter().collect();
            let new_s = (s.parse::<u32>().unwrap() * a).to_string();
            new_s.chars().collect()
        }
        Button::DivNum(a) => {
            let s: String = state.iter().collect();
            let new_s = (s.parse::<u32>().unwrap() / a).to_string();
            new_s.chars().collect()
        }
        Button::ReplaceChar(a, b) => state.iter().map(|c| if c == a { *b } else { *c }).collect(),
        Button::Oct => {
            let s: String = state.iter().collect();
            let num: u32 = s.parse().unwrap();
            let new_s = format!("{num:o}");
            new_s.chars().collect()
        }
        Button::Bksp => match state.len() {
            1 => vec!['0'],
            _ => state[..state.len() - 1].to_vec(),
        },
    }
}

fn part_1(buttons: &HashSet<Button>) -> u32 {
    let mut states: HashSet<Vec<char>> = HashSet::new();
    for presses in 0..=3 {
        for perm in (0..presses)
            .map(|_| buttons.iter())
            .multi_cartesian_product()
        {
            let mut state: Vec<char> = vec!['0'];
            for button in perm {
                state = next_state(&state, button);
            }
            states.insert(state);
        }
    }

    states
        .iter()
        .map(|state| {
            let s: String = state.iter().collect();
            s.parse::<u32>().unwrap()
        })
        .sum()
}

fn part_2(buttons: &HashSet<Button>) -> u32 {
    let mut states: HashSet<Vec<char>> = HashSet::from([vec!['0']]);
    let mut heads: Vec<Vec<char>> = vec![vec!['0']];

    while let Some(cand_state) = heads.pop() {
        for button in buttons {
            let state = next_state(&cand_state, button);
            if state.len() < 5 && !states.contains(&state) {
                states.insert(state.clone());
                heads.push(state);
            }
        }
    }

    states
        .iter()
        .map(|state| {
            let s: String = state.iter().collect();
            s.parse::<u32>().unwrap()
        })
        .sum()
}

fn main() {
    let buttons: HashSet<Button> = get_buttons("input.txt");
    let result_1 = part_1(&buttons);
    println!("Part 1 {result_1:?}");

    let result_2 = part_2(&buttons);
    println!("Part 2 {result_2:?}");
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn test_part_1() {
        let buttons: HashSet<Button> = HashSet::from([
            Button::Num(9),
            Button::MultNum(9),
            Button::DivNum(2),
            Button::ReplaceChar('1', '9'),
            Button::Oct,
            Button::Bksp,
        ]);
        let result = part_1(&buttons);
        assert_eq!(result, 4268);
    }
}

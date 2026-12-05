use itertools::Itertools;
use std::collections::BTreeSet;
use std::collections::HashMap;
use std::collections::HashSet;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

#[derive(Default)]
pub struct Machine {
    pub lights: Vec<bool>,
    pub buttons: Vec<Vec<usize>>,
}

impl Machine {
    fn next_state(&self, state: &mut Vec<bool>, button_idx: usize) {
        let button = &self.buttons[button_idx];
        for light_idx in button.iter() {
            state[*light_idx] = !state[*light_idx];
        }
    }
}

fn make_machines(file_name: &str) -> Vec<Machine> {
    let path = Path::new(file_name);
    let file = File::open(&path).expect("Can't find file");
    let reader = io::BufReader::new(file);
    let mut machines: Vec<Machine> = Vec::new();
    for machine_str in reader.lines() {
        let mut lights: Vec<bool> = Vec::new();
        let mut buttons: Vec<Vec<usize>> = Vec::new();
        for section_str in machine_str.unwrap().split_whitespace() {
            let chars: Vec<char> = section_str.chars().collect();
            let data: Vec<char> = chars[1..(chars.len() - 1)].iter().map(|x| *x).collect();
            match chars[0] {
                '[' => {
                    for c in data {
                        lights.push(match c {
                            '.' => false,
                            '#' => true,
                            _ => {
                                panic!("Light not recognised.");
                            }
                        });
                    }
                }
                '(' => {
                    let mut button: Vec<usize> = Vec::new();
                    let mut buf: String = String::new();
                    for c in data {
                        match c {
                            v if v.is_ascii_digit() => {
                                buf.push(c);
                            }
                            ',' => {
                                button.push(buf.parse().unwrap());
                                buf.clear()
                            }
                            _ => {
                                panic!("Must be a digit or comma.");
                            }
                        }
                    }
                    button.push(buf.parse().unwrap());
                    buttons.push(button);
                }
                '{' => {}
                _ => {
                    panic!("Unexpected bracket");
                }
            }
        }
        machines.push(Machine {
            lights: lights,
            buttons: buttons,
        });
    }
    machines
}

fn fewest_presses(machine: &Machine) -> usize {
    let button_idxs: Vec<usize> = (0..machine.buttons.len()).collect();
    for num_presses in 1..10 {
        for presses in button_idxs.iter().combinations(num_presses) {
            let mut state: Vec<bool> = vec![false; machine.lights.len()];
            for press in presses {
                machine.next_state(&mut state, *press);
            }
            if state == machine.lights {
                return num_presses;
            }
        }
    }
    panic!("Can't find fewest.");
}

fn part_1(file_name: &str) -> usize {
    let machines: Vec<Machine> = make_machines(file_name);
    let mut total = 0;
    for machine in machines {
        total += fewest_presses(&machine);
        println!("{:?}", total);
    }
    total
}
/*
fn fewest_joltage_presses(machine: &JoltageMachine) -> usize {
    let button_idxs: Vec<usize> = (0..machine.buttons.len()).collect();
    for num_presses in 1..17 {
        let pools = std::iter::repeat(button_idxs.iter().cloned())
            .take(num_presses)
            .collect::<Vec<_>>();
        for presses in pools.into_iter().multi_cartesian_product() {
            let mut state: Vec<usize> = vec![0; machine.joltages.len()];
            for press in presses {
                machine.next_state(&mut state, press);
                if state
                    .iter()
                    .zip(machine.joltages.iter())
                    .any(|(x, y)| x > y)
                {
                    break;
                }
            }
            if state == machine.joltages {
                return num_presses;
            }
        }
    }
    panic!("Can't find fewest.");
}
*/

/*
fn fewest_joltage_presses(machine: &JoltageMachine) -> usize {
    let mut button_idxs: Vec<usize> = (0..machine.buttons.len()).collect();
    button_idxs.sort_by_key(|x| machine.buttons[*x].len());
    button_idxs.reverse();
    let mut heads: HashSet<Vec<usize>> = HashSet::new();
    let mut counts: HashMap<Vec<usize>, usize> = HashMap::new();
    heads.insert(vec![0; machine.joltages.len()]);
    counts.insert(vec![0; machine.joltages.len()], 0);
    let mut min_count = 1000000;
    while heads.len() > 0 {
        //println!("counts {:?}", counts);
        //println!("min count {:?}", min_count);
        let mut sheads: Vec<Vec<usize>> = heads.iter().map(|x| x.clone()).collect();
        sheads.sort_by_key(|x| x.iter().sum::<usize>());
        let state = sheads.pop().unwrap();
        heads.remove(&state);
        let count = counts[&state];
        let new_count = count + 1;
        for button_idx in button_idxs.iter() {
            let new_state = machine.next_state(&state, *button_idx);
            let zipped_state: Vec<(usize, usize)> = new_state
                .iter()
                .zip(machine.joltages.iter())
                .map(|(x, y)| (*x, *y))
                .collect();

            if new_state == machine.joltages {
                min_count = min(min_count, count);
            } else if zipped_state.iter().all(|(x, y)| x <= y)
                && (new_count + zipped_state.iter().map(|(x, y)| y - x).max().unwrap()) < min_count
                && (!counts.contains_key(&new_state) || new_count < counts[&new_state])
            {
                heads.insert(new_state.clone());
                counts.insert(new_state.clone(), new_count);
            }
        }
    }
    min_count + 1
}
*/

/*
fn fewest_joltage_presses(machine: &JoltageMachine) -> usize {
    let equations = make_equations(machine);
    let mut cands: Vec<HashMap<usize, usize>> = Vec::new();
    cands.push(HashMap::new());

    for (button_idxs, tot_jolt) in equations {
        let mut new_cands: Vec<HashMap<usize, usize>> = Vec::new();
        while cands.len() > 0 {
            let cand = cands.pop().unwrap();
            let mut tot = 0;
            for (i, button_idx) in button_idxs.iter().enumerate() {
                if cand.contains_key(button_idx) {
                    tot += cand[button_idx];
                    if tot == tot_jolt && i == button_idxs.len() - 1 {
                        new_cands.push(cand.clone());
                    }
                } else if tot <= tot_jolt {
                    for i in 0..=(tot_jolt - tot) {
                        let mut new_map: HashMap<usize, usize> =
                            cand.iter().map(|(x, y)| (*x, *y)).collect();
                        new_map.insert(*button_idx, i);
                        cands.push(new_map);
                    }
                    break;
                }
            }
        }
        cands = new_cands;
    }

    cands.iter().map(|x| x.values().sum()).min().unwrap()
}
*/
fn part_2(file_name: &str) -> usize {
    println!("starting part 2");
    let machines: Vec<HashSet<Equation>> = make_joltage_machines(file_name);
    let mut total = 0;
    for machine in machines {
        total += fewest_joltage_presses(&machine);
        println!("{:?}", total);
    }
    total
}
#[derive(Default, Hash, PartialEq, Eq)]
pub struct Equation {
    pub buttons: BTreeSet<usize>,
    pub total: usize,
}

fn make_joltage_machines(file_name: &str) -> Vec<HashSet<Equation>> {
    let path = Path::new(file_name);
    let file = File::open(&path).expect("Can't find file");
    let reader = io::BufReader::new(file);
    let mut machines: Vec<HashSet<Equation>> = Vec::new();
    for machine_str in reader.lines() {
        let mut joltages: Vec<usize> = Vec::new();
        let mut button_list: Vec<HashSet<usize>> = Vec::new();
        for section_str in machine_str.unwrap().split_whitespace() {
            let chars: Vec<char> = section_str.chars().collect();
            let data: Vec<char> = chars[1..(chars.len() - 1)].iter().map(|x| *x).collect();
            match chars[0] {
                '{' => {
                    let mut buf: String = String::new();
                    for c in data {
                        match c {
                            v if v.is_ascii_digit() => {
                                buf.push(c);
                            }
                            ',' => {
                                joltages.push(buf.parse().unwrap());
                                buf.clear()
                            }
                            _ => {
                                panic!("Must be a digit or comma.");
                            }
                        }
                    }
                    joltages.push(buf.parse().unwrap());
                }
                '(' => {
                    let mut button: HashSet<usize> = HashSet::new();
                    let mut buf: String = String::new();
                    for c in data {
                        match c {
                            v if v.is_ascii_digit() => {
                                buf.push(c);
                            }
                            ',' => {
                                button.insert(buf.parse().unwrap());
                                buf.clear()
                            }
                            _ => {
                                panic!("Must be a digit or comma.");
                            }
                        }
                    }
                    button.insert(buf.parse().unwrap());
                    button_list.push(button);
                }
                '[' => {}
                _ => {
                    panic!("Unexpected bracket");
                }
            }
        }
        let mut equations: HashSet<Equation> = HashSet::new();
        for (i, joltage) in joltages.into_iter().enumerate() {
            let mut buttons: BTreeSet<usize> = BTreeSet::new();
            for (j, button_set) in button_list.iter().enumerate() {
                if button_set.contains(&i) {
                    buttons.insert(j);
                }
            }
            equations.insert(Equation {
                total: joltage,
                buttons: buttons,
            });
        }
    }
}

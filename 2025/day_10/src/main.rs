use std::collections::BTreeSet;
use std::fs::read_to_string;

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

fn process_button(
    cands: &BTreeSet<Vec<usize>>,
    btns_done: &BTreeSet<usize>,
    btn: &usize,
    max_j: &usize,
) -> BTreeSet<Vec<usize>> {
    let mut new_cands: BTreeSet<Vec<usize>> = BTreeSet::new();
    for cand in cands {
        let total: usize = btns_done.iter().map(|x| cand[*x]).sum();
        if total <= *max_j {
            for i in 0..=(max_j - total) {
                let mut new_cand = cand.clone();
                new_cand[*btn] = i;
                new_cands.insert(new_cand);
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
fn process_equation(
    equation: &Equation,
    buttons_done: &BTreeSet<usize>,
    cands: &BTreeSet<Vec<usize>>,
) -> BTreeSet<Vec<usize>> {
    let buttons_todo: BTreeSet<usize> = &equation.buttons - buttons_done;
    let mut final_cands: BTreeSet<Vec<usize>> = BTreeSet::new();
    if buttons_todo.is_empty() {
        for cand in cands {
            let total: usize = equation.buttons.iter().map(|x| cand[*x]).sum();
            if total == equation.total {
                final_cands.insert(cand.clone());
            }
        }
    } else {
        let mut button_iter = buttons_todo.iter();
        let final_button = button_iter.next().unwrap();
        let mut new_cands: BTreeSet<Vec<usize>> = cands.iter().cloned().collect();
        let mut btns_done = &equation.buttons - &buttons_todo;
        for btn in button_iter {
            new_cands = process_button(&new_cands, &btns_done, btn, &equation.total);
            btns_done.insert(*btn);
        }
        for cand in new_cands {
            let total: usize = equation.buttons.iter().map(|x| cand[*x]).sum();
            if total <= equation.total {
                let mut final_cand = cand.clone();
                final_cand[*final_button] = equation.total - total;
                final_cands.insert(final_cand);
            }
        }
    }
    final_cands
}

fn process_machine(equations: &BTreeSet<Equation>) -> usize {
    let max_button: usize = equations
        .iter()
        .map(|x| *x.buttons.iter().max().unwrap())
        .max()
        .unwrap();
    let mut cands: BTreeSet<Vec<usize>> = BTreeSet::from([vec![0; max_button + 1]]);
    let mut new_equations: Vec<&Equation> = equations.iter().collect();
    new_equations.sort_by_key(|eqn| eqn.buttons.len());
    let mut buttons_done: BTreeSet<usize> = BTreeSet::new();
    let mut next_equation = new_equations.remove(0);
    loop {
        println!("processing equation {:?}", next_equation);
        cands = process_equation(next_equation, &buttons_done, &cands);
        buttons_done.extend(&next_equation.buttons);
        if new_equations.is_empty() {
            break;
        } else {
            let mut cand_eqn_idx = 0;
            for eqn_idx in 1..new_equations.len() {
                if (&new_equations[eqn_idx].buttons - &buttons_done).len()
                    < (&new_equations[cand_eqn_idx].buttons - &buttons_done).len()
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
    cands.iter().map(|x| x.iter().sum()).min().unwrap()
}
*/
fn part_2(file_name: &str) -> usize {
    println!("starting part 2");
    let machines: Vec<HashSet<Equation>> = make_joltage_machines(file_name);
    let mut total = 0;
    for machine in machines {
        total += fewest_joltage_presses(&machine);
        println!("{:?}", total);
    let input_str = read_to_string(file_name).expect("Can't open file");
    let mut min_presses: usize = 0;
    for machine in make_machines(&input_str) {
        println!("processing machine {:?}", machine);
        min_presses += process_machine(&machine);
        println!("min_presses {:?}", min_presses);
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
fn main() {
    let total_2 = part_2("input.txt");
    println!("{total_2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_2_example() {
        let total = part_2("example.txt");
        assert_eq!(total, 33);
    }
    #[test]
    fn test_process_machine_example() {
        let equations: BTreeSet<Equation> = BTreeSet::from([
            Equation {
                buttons: BTreeSet::from([4, 5]),
                total: 3,
            },
            Equation {
                buttons: BTreeSet::from([1, 5]),
                total: 5,
            },
            Equation {
                buttons: BTreeSet::from([2, 3, 4]),
                total: 4,
            },
            Equation {
                buttons: BTreeSet::from([0, 1, 3]),
                total: 7,
            },
        ]);
        let total = process_machine(&equations);
        assert_eq!(total, 10);
    }

    #[test]
    fn test_process_equation_example() {
        let equation = Equation {
            buttons: BTreeSet::from([4, 5]),
            total: 3,
        };
        println!("processing equation {:?}", equation);
        let buttons_done: BTreeSet<usize> = BTreeSet::new();
        let cands: BTreeSet<Vec<usize>> = BTreeSet::from([vec![0; 6]]);
        println!("cands_initial {:?}", cands);

        let cands_final = process_equation(&equation, &buttons_done, &cands);
        println!("cands_final {:?}", cands_final);

        assert_eq!(cands_final.len(), 10);
    }

    #[test]
    fn test_process_machine_long() {
        println!("running test");
        let equations = make_machine(
            "(0,2,3,4,5,6,7) (0,2,3,4,7) (5,6) (2,7,8) (0,1,2,3,6,7,8) (0,1,2,3,4,5,6,7) (4,8) (2,4,5,6,7,8) (1,4) {30,31,60,30,46,40,51,60,42}",
        );
        println!("processing equations {:?}", equations);
        let total = process_machine(&equations);
        assert_eq!(total, 10);
    }

    #[test]
    fn test_process_equation_long() {
        let equation = Equation {
            buttons: BTreeSet::from([0, 1, 3, 4, 5, 7]),
            total: 60,
        };
        println!("processing equation {:?}", equation);
        let buttons_done: BTreeSet<usize> = BTreeSet::new();
        let cands: BTreeSet<Vec<usize>> = BTreeSet::from([vec![0; 8]]);
        let cands = process_equation(&equation, &buttons_done, &cands);

        assert_eq!(cands.len(), 10);
    }
}

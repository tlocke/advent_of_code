use std::collections::BTreeSet;
use std::fs::read_to_string;

#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
struct Equation {
    buttons: BTreeSet<usize>,
    total: usize,
}

fn make_machine(machine_str: &str) -> BTreeSet<Equation> {
    let mut buttons: Vec<BTreeSet<usize>> = Vec::new();
    let mut totals: Vec<usize> = Vec::new();
    for section_str in machine_str.split_whitespace() {
        let chars: Vec<char> = section_str.chars().collect();
        match chars[0] {
            '[' => {}
            '(' => {
                let buttons_str: String = chars[1..(chars.len() - 1)].iter().collect();
                let button: BTreeSet<usize> =
                    buttons_str.split(',').map(|x| x.parse().unwrap()).collect();
                buttons.push(button);
            }
            '{' => {
                let j_strs: String = chars[1..(chars.len() - 1)].iter().collect();
                for jstr in j_strs.split(',') {
                    totals.push(jstr.parse().unwrap());
                }
            }
            _ => panic!("Character not recognized"),
        }
    }
    let mut equations: BTreeSet<Equation> = BTreeSet::new();
    for (i, total) in totals.iter().enumerate() {
        let mut btns: BTreeSet<usize> = BTreeSet::new();
        for (j, btn) in buttons.iter().enumerate() {
            if btn.contains(&i) {
                btns.insert(j);
            }
        }
        equations.insert(Equation {
            buttons: btns,
            total: *total,
        });
    }
    equations
}

fn make_machines(input_str: &str) -> Vec<BTreeSet<Equation>> {
    let mut machines: Vec<BTreeSet<Equation>> = Vec::new();
    for machine_str in input_str.lines() {
        let equations: BTreeSet<Equation> = make_machine(machine_str);
        machines.push(equations);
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
    new_cands
}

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
                    cand_eqn_idx = eqn_idx;
                }
            }
            next_equation = new_equations.remove(cand_eqn_idx);
        }
    }
    cands.iter().map(|x| x.iter().sum()).min().unwrap()
}

fn part_2(file_name: &str) -> usize {
    let input_str = read_to_string(file_name).expect("Can't open file");
    let mut min_presses: usize = 0;
    for machine in make_machines(&input_str) {
        println!("processing machine {:?}", machine);
        min_presses += process_machine(&machine);
        println!("min_presses {:?}", min_presses);
    }
    min_presses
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

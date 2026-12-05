use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::HashMap;
use std::collections::btree_map::Entry;
use std::fs::read_to_string;

#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
struct Machine {
    buttons: Vec<BTreeSet<usize>>,
    totals: Joltage,
}

fn make_machine(machine_str: &str) -> Machine {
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
    Machine { buttons, totals }
}

fn make_machines(input_str: &str) -> Vec<Machine> {
    let mut machines: Vec<Machine> = Vec::new();
    for machine_str in input_str.lines() {
        machines.push(make_machine(machine_str));
    }
    machines
}

type State = Vec<usize>;
type Joltage = Vec<usize>;

fn next_states(state: &State) -> Vec<State> {
    let mut states = Vec::new();
    for (i, _) in state.iter().enumerate() {
        let mut new_state = State::new();
        for (j, v) in state.iter().enumerate() {
            let mut val = *v;
            if i == j {
                val += 1;
            }
            new_state.push(val);
        }
        states.push(new_state);
    }
    states
}

fn find_joltage(machine: &Machine, state: &State) -> Joltage {
    let mut joltage: Joltage = vec![0usize; machine.totals.len()];

    for (i, presses) in state.iter().enumerate() {
        for j_index in machine.buttons[i].iter() {
            joltage[*j_index] += presses;
        }
    }
    joltage
}

fn find_closest_state(heads: &HashMap<State, usize>) -> State {
    heads
        .iter()
        .min_by_key(|(_, v)| *v)
        .map(|(k, _)| k)
        .unwrap()
        .clone()
}

fn process_machine(machine: &Machine) -> usize {
    let mut joltages: BTreeMap<Joltage, usize> = BTreeMap::new();
    let mut heads: HashMap<State, usize> =
        HashMap::from([(vec![0usize; machine.buttons.len()], 0)]);

    while !heads.is_empty() {
        /*
                println!("heads {:?}", heads);
                println!("joltages {:?}", joltages);
        */

        let closest_state = find_closest_state(&heads);
        /*
        println!(
            "closest state {:?} distance {:?} ",
            closest_state, heads[&closest_state]
        );
        */
        heads.remove(&closest_state);

        for state in next_states(&closest_state) {
            let joltage = find_joltage(machine, &state);
            let presses: usize = state.iter().sum();
            let difference: Vec<i32> = machine
                .totals
                .iter()
                .zip(joltage.iter())
                .map(|(x, y)| i32::try_from(*x).unwrap() - i32::try_from(*y).unwrap())
                .collect();
            let overshot = difference.iter().any(|&x| x < 0);
            if !overshot {
                let distance_i32: i32 = difference.iter().sum();
                let distance: usize = usize::try_from(distance_i32).unwrap();
                match joltages.entry(joltage.clone()) {
                    Entry::Occupied(mut e) => {
                        if *e.get() > presses {
                            *e.get_mut() = presses; // or e.insert(new) to get the old value back
                            heads.insert(state.clone(), distance);
                        }
                    }
                    Entry::Vacant(e) => {
                        e.insert(presses);
                        heads.insert(state.clone(), distance);
                    }
                };
            }
        }
    }
    joltages[&machine.totals]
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
    fn test_find_joltage() {
        println!("running test");
        let machine = make_machine("(3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}");
        println!("processing machine {:?}", machine);
        let total = find_joltage(&machine, &vec![7, 0, 0, 0, 0, 1]);
        assert_eq!(total, vec![1, 1, 0, 7]);
    }

    #[test]
    fn part_2_example() {
        let total = part_2("example.txt");
        assert_eq!(total, 33);
    }

    #[test]
    fn test_process_machine_example_1() {
        println!("running test");
        let machine = make_machine("(3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}");
        println!("processing machine {:?}", machine);
        let total = process_machine(&machine);
        assert_eq!(total, 10);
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
}

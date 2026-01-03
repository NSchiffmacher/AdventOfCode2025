use std::fs::read_to_string;
use std::io::{self, Write};
use z3::ast::Int;
use z3::*;

#[allow(unused_imports)]
use itertools::Itertools;


pub struct Solution {
    machines: Vec<Machine>,
}

type T = i64;

#[derive(Clone)]
pub struct Machine {
    target_state: T,
    max_state: T,

    buttons_total: Vec<T>,
    buttons: Vec<Vec<usize>>,

    target_joltages: Vec<usize>,
}

impl Machine {
    fn required_presses(&self, target_state: T) -> Option<usize> {
        for buttons in self.buttons_total.iter().powerset().skip(1) {
                let state = buttons.iter().fold(0, |acc, &&b| acc ^ b) & self.max_state;
                if state == target_state {
                    return Some(buttons.len());
            }
        }
        None
    }
}

impl From<&str> for Machine {
    fn from(value: &str) -> Self {
        // First, find the target state and max state (between [])
        let (_, state, value) = value.split(&['[', ']']).collect_tuple().unwrap();
        let max_state = 2_i64.pow(state.len() as u32) - 1;
        let target_state = state.chars().rev().fold(0, |acc, c| {
            (acc << 1) | if c == '#' { 1 } else { 0 }
        });

        let (buttons_total_str, joltages, _) = value.split(&['{', '}']).collect_tuple().unwrap();
        let buttons_total = buttons_total_str.trim().split(' ').map(|s| {
            s.strip_prefix('(').unwrap().strip_suffix(')').unwrap().split(',').fold(0, |acc, n| {
                acc + 2_i64.pow(n.trim().parse::<u32>().unwrap())
            })
        }).collect();
        let buttons = buttons_total_str.trim().split(' ').map(|s| {
            s.strip_prefix('(').unwrap().strip_suffix(')').unwrap().split(',').map(|n| {
                n.trim().parse::<usize>().unwrap()
            }).collect()
        }).collect();

        let target_joltages = joltages.trim().split(',').map(|n| n.trim().parse::<usize>().unwrap()).collect();

        Self {
            target_state,
            max_state,
            buttons_total,
            buttons,
            target_joltages,
        }
    }
}

impl Solution {
    pub fn init() -> Self {
        let mut machines = Vec::new();
        for line in read_to_string("inputs/day10.txt").unwrap().lines() {
            machines.push(Machine::from(line));
        }

        Self {
            machines,
        }
    }

    fn part1(&mut self) -> usize {
        let mut total_presses = 0;
        for machine in &self.machines {
            total_presses += machine.required_presses(machine.target_state).expect(&format!("Could not find solution for machine with target state {:0width$b}", machine.target_state, width = machine.max_state.count_ones() as usize));
        }
        total_presses
    }

    fn part2(&mut self) -> T {
        let mut total_presses = 0;
        for (_i, machine) in self.machines.iter().enumerate() {
            // let mut state = vec![0; machine.target_joltages.len()];
            // total_presses += test(machine, &mut state);

            let optimizer = Optimize::new();

            let button_presses = (0..machine.buttons.len()).map(|i| {
                let b = Int::fresh_const(format!("b{}", i).as_str());
                optimizer.assert(&b.ge(&Int::from_i64(0)));
                b
            }).collect::<Vec<_>>();

            for (j, joltage) in machine.target_joltages.iter().enumerate() {
                let mut sum = Int::from_i64(0);
                for (b, button) in machine.buttons.iter().enumerate() {
                    if button.contains(&j) {
                        sum = sum + &button_presses[b];
                    }
                }
                optimizer.assert(&sum.eq(&Int::from_i64(*joltage as i64)));
            }

            let mut total_button_presses = Int::from_i64(0);
            for b in &button_presses {
                total_button_presses = total_button_presses + b;
            }
            
            optimizer.minimize(&total_button_presses);
            assert_eq!(optimizer.check(&[]), z3::SatResult::Sat);

            let model = optimizer.get_model().expect("Could not get model");
            let presses: T = model.eval(&total_button_presses, true).unwrap().as_i64().unwrap();
            // println!("Machine {} solved with {} presses", i + 1, presses);
            total_presses += presses;
        }
        total_presses
    }

    pub fn solve(&mut self) {
        println!("========= DAY 10 ========");
        print!("Solving part 1: ");
        io::stdout().flush().unwrap();

        let start = std::time::Instant::now();
        let part1 = self.part1();
        let part1_time = start.elapsed();
        println!("{:?} (took {:?})", part1, part1_time);

        print!("Solving part 2: ");
        io::stdout().flush().unwrap();
        let start = std::time::Instant::now();
        let part2 = self.part2();
        let part2_time = start.elapsed();
        println!("{:?} (took {:?})", part2, part2_time);
        println!();
    }
}

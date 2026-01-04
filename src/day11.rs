use std::collections::HashMap;
use std::fs::read_to_string;
use std::fmt::Debug;
use std::io::{self, Write};

#[allow(unused_imports)]
use itertools::Itertools;

pub struct Solution {
    devices: HashMap<String, Device>,
}

#[derive(Clone)]
struct Device {
    pub name: String,
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
}

impl Device {
    fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            inputs: Vec::new(),
            outputs: Vec::new(),
        }
    }

    fn add_input(&mut self, input: &str) {
        self.inputs.push(input.to_string());
    }

    fn add_output(&mut self, output: &str) {
        self.outputs.push(output.to_string());
    }
}

impl Debug for Device {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}<{:?} ({:?})>", self.name, self.outputs, self.inputs)
    }
}

impl Solution {
    pub fn init() -> Self {
        let mut devices = HashMap::new();
        for line in read_to_string("inputs/day11.txt").unwrap().lines() {
            let (name, rest) = line.split_once(": ").unwrap();
            for out in rest.split_whitespace() {
                devices.entry(name.to_string()).or_insert_with(|| Device::new(name)).add_output(out);
                devices.entry(out.to_string()).or_insert_with(|| Device::new(out)).add_input(name);
            }
        }

        Self {
            devices,
        }
    }

    fn count_paths(current_name: &str, target_name: &str, devices: &HashMap<String, Device>, cache: &mut HashMap<String, usize>) -> usize {
        if current_name == target_name { return 1; };

        // Check if the result is cached
        if let Some(&num_paths) = cache.get(current_name) {
            return num_paths
        }

        // Otherwise, count
        for out in &devices.get(current_name).unwrap().outputs {
            let paths_from_out = Self::count_paths(out, target_name, devices, cache);

            // Cache the result
            let entry = cache.entry(current_name.to_string()).or_insert(0);
            *entry += paths_from_out;
        }

        *cache.get(current_name).unwrap_or(&0)
    }

    fn part1(&mut self) -> usize {
        Self::count_paths("you", "out", &self.devices, &mut HashMap::new())
    }

    fn part2(&mut self) -> usize {
        // Actually also works without exclusion, and without caring about order ?
        Self::count_paths("svr", "fft", &self.devices, &mut HashMap::new())
         * Self::count_paths("fft", "dac", &self.devices, &mut HashMap::new())
         * Self::count_paths("dac", "out", &self.devices, &mut HashMap::new())
    }

    pub fn solve(&mut self) {
        println!("========= DAY 11 ========");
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
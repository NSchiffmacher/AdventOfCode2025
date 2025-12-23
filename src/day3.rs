use std::fs::read_to_string;
use std::io::{self, Write};

#[allow(unused_imports)]
use itertools::Itertools;

pub struct Solution {
    lines: Vec<String>,
}

impl Solution {
    pub fn init() -> Self {
        let mut lines = Vec::new();
        for line in read_to_string("inputs/day3.txt").unwrap().lines() {
            lines.push(line.to_string());
        }

        Self {
            lines,
        }
    }

    fn part1(&mut self) -> u32 {
        let mut result = 0;
        for line in &self.lines {
            let jolts = line.chars().map(|c| c.to_digit(10).unwrap()).collect::<Vec<u32>>();
            let mut first_index = jolts.len() - 1- jolts.iter().rev().position_max().unwrap();
            let mut second_index = first_index;
            match first_index {
                index if index == jolts.len() - 1 => {
                    first_index = jolts[0..index].iter().position_max().unwrap();
                }
                index => {
                    second_index = jolts[index + 1..].iter().position_max().unwrap() + index + 1;
                }
            }
            result += jolts[first_index] * 10 + jolts[second_index];
        }
        result
    }

    fn part2(&mut self) -> u64 {
        let mut result = 0;
        for line in &self.lines {
            let mut jolts: Vec<u64> = line.chars().map(|c| c.to_digit(10).unwrap() as u64).collect::<Vec<u64>>();
            let mut elements: Vec<u64> = vec![];

            let m = 12;
            for i in 0..m {
                if jolts.len() == 1 {
                    elements.push(jolts[0]);
                    continue;
                }
                if jolts.is_empty() {
                    panic!("Empty jolts");
                }
                let slice = &jolts[..jolts.len() + 1 + i - m];
                let first_max_index = slice.len() - 1 - slice.iter().rev().position_max().unwrap();

                elements.push(slice[first_max_index]);
                jolts = jolts[first_max_index + 1..].to_vec();
            }

            // Convert the vec<u32> to a number
            let number = elements.iter().fold(0, |acc, &x| acc * 10 + x);
            result += number;
        }
        result
    }

    pub fn solve(&mut self) {
        println!("========= DAY 3 ========");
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
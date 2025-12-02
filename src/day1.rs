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
        for line in read_to_string("inputs/day1.txt").unwrap().lines() {
            lines.push(line.to_string());
        }

        Self {
            lines,
        }
    }

    fn part1(&mut self) -> i32 {
        let mut result = 0;
        let mut dial = 50;
        for line in &self.lines {
            let c = line.chars().next().unwrap();
            let sign = match c {
                'R' => 1,
                'L' => -1,
                _ => panic!("Unexpected sign"),
            };
            let value: i32 = line[1..].parse().unwrap();
            dial = (100 + dial + sign * value) % 100;
            if dial == 0 {
                result += 1;
            }
        }
        result
    }

    fn part2(&mut self) -> i32{
        let mut result = 0;
        let mut dial = 50;
        for line in &self.lines {
            let c = line.chars().next().unwrap();
            let value: i32 = line[1..].parse().unwrap();
            match c {
                'R' => {
                    let y = dial - value;
                    result += (dial - 1).div_euclid(100) - (y - 1).div_euclid(100);
                    dial = y.rem_euclid(100);
                },
                'L' => {
                    let y = dial + value;
                    result += y.div_euclid(100) - dial.div_euclid(100);
                    dial = y.rem_euclid(100);
                },
                _ => panic!("Unexpected sign"),
            };
        }
        result
    }

    pub fn solve(&mut self) {
        println!("========= DAY 1 ========");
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
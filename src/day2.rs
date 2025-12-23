use std::fs::read_to_string;
use std::io::{self, Write};

#[allow(unused_imports)]
use itertools::Itertools;

pub struct Solution {
    lines: Vec<String>,
    ranges: Vec<Range>,
}

#[derive(Debug, Clone, Copy)]
pub struct Range {
    pub start: usize,
    pub end: usize,
}
impl From<&str> for Range {
    fn from(s: &str) -> Self {
        let (start, end) = s.split_once('-').unwrap();
        Range {
            start: start.parse().unwrap(),
            end: end.parse().unwrap(),
        }
    }
}
impl IntoIterator for Range {
    type Item = usize;
    type IntoIter = std::ops::RangeInclusive<usize>;

    fn into_iter(self) -> Self::IntoIter {
        self.start..=self.end
    }
}

impl Solution {
    pub fn init() -> Self {
        let mut lines = Vec::new();
        for line in read_to_string("inputs/day2.txt").unwrap().lines() {
            lines.push(line.to_string());
        }

        Self {
            ranges: lines[0].split(',').map(Range::from).collect(),
            lines,
        }
    }

    fn part1(&mut self) -> usize {
        let mut result = 0;
        for range in &self.ranges {
            for value in range.into_iter() {
                let is_valid = !Self::equal_parts(&value.to_string(), 2);
                if !is_valid {
                    result += value;
                }
            }
        }
        result
    }

    fn equal_parts(s: &str, parts: usize) -> bool {
        if s.len() % parts != 0 {
            return false; // Cannot be evenly divided
        }

        let part_len = s.len() / parts;
        let first_part = &s[0..part_len];
        (0..parts)
            .map(|i| &s[i * part_len..(i + 1) * part_len])
            .all(|part| part == first_part)
    }

    fn part2(&mut self) -> usize {
        let mut result = 0;
        for range in &self.ranges {
            for value in range.into_iter() {
                let s = value.to_string();
                let is_valid = (2..=s.len()).all(|parts| !Self::equal_parts(&s, parts));
                if !is_valid {
                    result += value;
                }
            }
        }
        result
    }

    pub fn solve(&mut self) {
        println!("========= DAY 2 ========");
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
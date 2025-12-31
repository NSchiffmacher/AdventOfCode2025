use std::fs::read_to_string;
use std::io::{self, Write};

#[allow(unused_imports)]
use itertools::Itertools;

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
impl Range {
    fn is_in(self, value: usize) -> bool {
        value >= self.start && value <= self.end
    }

    fn size(&self) -> usize {
        self.end - self.start + 1
    }
}

pub struct Solution {
    ranges: Vec<Range>,
    values: Vec<usize>,
}

impl Solution {
    pub fn init() -> Self {
        let content = read_to_string("inputs/day5.txt").unwrap();
        let (ranges, values) = content.split_once("\r\n\r\n").unwrap();
        let ranges = ranges.lines().map(|line| Range::from(line)).collect();
        let values = values.lines().map(|line| line.parse().unwrap()).collect();


        Self {
            ranges,
            values,
        }
    }

    fn part1(&mut self) -> usize {
        let mut count = 0;
        for &value in &self.values {
            for range in &self.ranges {
                if range.is_in(value) {
                    count += 1;
                    break;
                }
            }
        }
        count
    }

    fn part2(&mut self) -> usize {
        let min = self.ranges.iter().map(|r| r.start).min().unwrap();
        let max = self.ranges.iter().map(|r| r.end).max().unwrap();
        
        let mut spoiled_intervals = vec![Range { start: min, end: max }];
        for current in &self.ranges {
            // The items in range are fresh, so we need to iterate over the current ranges, and remove the parts that are in 'range'
            let mut next_spoiled_intervals = vec![];
            for spoiled in &spoiled_intervals {
                if current.end < spoiled.start || current.start > spoiled.end {
                    // No overlap
                    next_spoiled_intervals.push(*spoiled);
                } else {
                    // Overlap exists
                    if current.start > spoiled.start {
                        next_spoiled_intervals.push(Range {
                            start: spoiled.start,
                            end: current.start - 1,
                        });
                    }
                    if current.end < spoiled.end {
                        next_spoiled_intervals.push(Range {
                            start: current.end + 1,
                            end: spoiled.end,
                        });
                    }
                }
            }
            spoiled_intervals = next_spoiled_intervals;
        }


        (max - min + 1) - spoiled_intervals.iter().map(|r| r.size()).sum::<usize>() // Number of fresh values
    }

    pub fn solve(&mut self) {
        println!("========= DAY 5 ========");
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
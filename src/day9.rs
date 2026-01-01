use std::fs::read_to_string;
use std::io::{self, Write};

#[allow(unused_imports)]
use itertools::Itertools;

pub type T = i64;

pub struct Solution {
    corners: Vec<(T, T)>,
}

impl Solution {
    pub fn init() -> Self {
        let mut corners = Vec::new();
        for line in read_to_string("inputs/day9.txt").unwrap().lines() {
            let (x, y) = line.split_once(',').unwrap();
            corners.push((x.parse::<T>().unwrap(), y.parse::<T>().unwrap()));
        }

        Self {
            corners,
        }
    }

    fn part1(&mut self) -> T {
        // Construct all the rectangles
        let res = self.corners.iter()
            .tuple_combinations()
            .map(|(p1, p2)| {
                ((p1.0 - p2.0).abs() + 1) * ((p1.1 - p2.1).abs() + 1)
            })
            .max();
        res.unwrap()
    }

    fn part2(&mut self) -> T {
        // Construct all the lines
        let outside_lines = self.corners.iter().circular_tuple_windows().collect::<Vec<(&(T, T), &(T, T))>>();

        // Construct all the rectangles
        let res = self.corners.iter()
            .tuple_combinations()
            .map(|(p1, p2)| {
                let area = ((p1.0 - p2.0).abs() + 1) * ((p1.1 - p2.1).abs() + 1);
                (p1, p2, area)
            })
            .sorted_by_key(|t| t.2)
            .rev()
            .find(|(p1, p2, _area)| {
                outside_lines.iter().all(|(l1, l2)| {
                    let to_left = p1.0.max(p2.0) <= l1.0.min(l2.0);
                    let to_right = p1.0.min(p2.0) >= l1.0.max(l2.0);
                    let above = p1.1.min(p2.1) >= l1.1.max(l2.1);
                    let below = p1.1.max(p2.1) <= l1.1.min(l2.1);
                    to_left || to_right || above || below
                })
            });
        res.unwrap().2
    }

    pub fn solve(&mut self) {
        println!("========= DAY 9 ========");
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
use std::fs::read_to_string;
use std::io::{self, Write};

#[allow(unused_imports)]
use itertools::Itertools;

pub struct Solution {
    map: Vec<Vec<char>>,
    splitters: Vec<Splitter>,
}

pub struct Splitter {
    pub position: (usize, usize),
    pub neighboors: Vec<(usize, usize)>,
}

impl Solution {
    pub fn init() -> Self {
        let mut map: Vec<Vec<char>> = Vec::new();
        let mut start_line= None;
        for line in read_to_string("inputs/day7.txt").unwrap().lines() {
            if start_line.is_none() {
                start_line = Some(line.to_string());
            }
            map.push(line.chars().collect());
        }

        let start = start_line.unwrap().find(|c| c == 'S').unwrap();
        map[0][start] = '|';

        Self {
            map,
            splitters: Vec::new(),
        }
    }

    fn print_map<T: std::fmt::Display>(map: &Vec<Vec<T>>) {
        for row in map {
            for c in row {
                print!("{}", c);
            }
            println!();
        }
    }

    fn part1(&mut self) -> i32 {
        // Propagate the beam downwards
        let mut map = self.map.clone();
        for i in 1..map.len() {
            for j in 0..map[i].len() {
                if map[i-1][j] == '|' && map[i][j] == '.' {
                    map[i][j] = '|';
                }
                else if map[i-1][j] == '|' && map[i][j] == '^' {
                    map[i][j-1] = '|';
                    map[i][j+1] = '|';
                }
            }
        }

        // Count the activated splitters
        let mut count = 0;
        for i in 1..map.len() {
            for j in 0..map[i].len() {
                if map[i-1][j] == '|' && map[i][j] == '^' {
                    count += 1;
                }
            }
        }
        count
    }

    fn part2(&mut self) -> i64 {
        // Propagate the beam downwards
        let mut map = self.map.clone().iter().map(|r| r.iter().map(|&c| if c == '^' { -1 } else if c == '|' { 1 } else { 0 }).collect()).collect::<Vec<Vec<i64>>>();
        for i in 1..map.len() {
            for j in 0..map[i].len() {
                if map[i-1][j] >= 0 && map[i][j] >= 0 {
                    map[i][j] += map[i-1][j];
                }
                if map[i-1][j] > 0 && map[i][j] == -1 {
                    map[i][j-1] += map[i-1][j];
                    map[i][j+1] += map[i-1][j];
                }
            }
        }

        map.iter().last().unwrap().into_iter().sum()
    }

    pub fn solve(&mut self) {
        println!("========= DAY 7 ========");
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
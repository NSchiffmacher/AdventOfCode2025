use std::collections::HashSet;
use std::fs::read_to_string;
use std::io::{self, Write};

#[allow(unused_imports)]
use itertools::Itertools;

pub struct Solution {
    lines: Vec<String>,
    width: usize,
    height: usize,
    map: Vec<Vec<Cell>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    Empty,
    Paper,
}

const PAPER: char = '@';
const EMPTY: char = '.';
impl Cell {
    pub fn to_char(&self) -> char {
        match self {
            Cell::Empty => EMPTY,
            Cell::Paper => PAPER,
        }
    }
}
impl From<char> for Cell {
    fn from(c: char) -> Self {
        match c {
            PAPER => Cell::Paper,
            EMPTY => Cell::Empty,
            _ => panic!("Unknown cell char {}", c),
        }
    }
}

impl Solution {
    pub fn init() -> Self {
        let mut lines = Vec::new();
        for line in read_to_string("inputs/day4.txt").unwrap().lines() {
            lines.push(line.to_string());
        }

        let height = lines.len();
        let width = lines[0].len();
        let map = lines.iter()
            .map(|line| line.chars().map(Cell::from).collect())
            .collect();

        Self {
            lines,
            width,
            height,
            map,
        }
    }

    fn part1(&mut self) -> usize{
        // For each cell that is paper, count the number of papers around it 
        let mut res = 0;
        for y in 0..self.height {
            for x in 0..self.width {
                if self.map[y][x] == Cell::Empty {
                    continue;
                }
                let count = self.count_adjacent_papers(x, y); 
                if count < 4 {
                    res += 1;
                }
            }
        }
        res
    }

    fn count_adjacent_papers(&self, x: usize, y: usize) -> usize {
        let mut count = 0;
        for dy in -1..=1 {
            for dx in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let nx = x as isize + dx;
                let ny = y as isize + dy;
                if nx >= 0 && nx < self.width as isize && ny >= 0 && ny < self.height as isize {
                    if self.map[ny as usize][nx as usize] == Cell::Paper {
                        count += 1;
                    }
                }
            }
        }
        count
    }

    fn part2(&mut self) -> usize {
        // Find the coordinates of all the papers
        let mut papers: HashSet<(usize, usize)> = self.map.iter().enumerate()
            .flat_map(|(y, row)| {
                row.iter().enumerate()
                    .filter_map(move |(x, &cell)| if cell == Cell::Paper { Some((x, y)) } else { None })
            })
            .collect::<HashSet<(usize, usize)>>();

        // Try the naive approach
        let mut res = 0;
        loop {
            let mut to_remove = Vec::new();
            for &(x, y) in &papers {
                let count = self.count_adjacent_papers(x, y);
                if count < 4 {
                    to_remove.push((x, y));
                }
            }
            if to_remove.is_empty() {
                break;
            }
            for (x, y) in to_remove {
                self.map[y][x] = Cell::Empty;
                papers.remove(&(x, y));
                res += 1;
            }
        }
        res
    }

    pub fn solve(&mut self) {
        println!("========= DAY 4 ========");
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
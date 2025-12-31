use std::fmt::Debug;
use std::fs::read_to_string;
use std::io::{self, Write};

#[allow(unused_imports)]
use itertools::Itertools;

pub struct Solution {
    problems: Vec<Problem>,
}

pub enum Operator {
    Add,
    Multiply,
}
impl TryFrom<char> for Operator {
    type Error = ();
    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            '+' => Ok(Operator::Add),
            '*' => Ok(Operator::Multiply),
            ' ' => Err(()),
            _ => panic!("Unknown operator: {}", c),
        }
    }
}

pub type T = i64;
pub struct Problem {
    values: Vec<String>,
    operator: Operator,
}

impl Problem {
    pub fn new(operator: Operator) -> Self {
        Self {
            values: Vec::new(),
            operator,
        }
    }

    pub fn add_value(&mut self, value: String) {
        self.values.push(value);
    }

    fn compute(&self, values: Vec<T>) -> T {
        let acc = match self.operator {
            Operator::Add => 0,
            Operator::Multiply => 1,
        };
        values.iter().fold(acc, |acc, x| match self.operator {
            Operator::Add => acc + x,
            Operator::Multiply => acc * x,
        })
    }

    pub fn solve_part1(&self) -> T {
        self.compute(
            self.values
                .iter()
                .map(|s| s.trim().parse::<T>().unwrap())
                .collect(),
        )
    }

    pub fn solve_part2(&self) -> T {
        let str_len = self.values[0].len();
        let mut modified_values = vec![];

        for i in 0..str_len {
            let mut string_repr = String::new();
            for value in &self.values {
                let c = value.chars().nth(i).unwrap();
                if c != ' ' {
                    string_repr.push(c);
                } 
            }
            modified_values.push(string_repr.parse::<T>().unwrap());
        }
        
        self.compute(
            modified_values
        )
    }
}
impl Debug for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let op_str = match self.operator {
            Operator::Add => "+",
            Operator::Multiply => "*",
        };
        write!(f, "Problem {{ values: {:?}, operator: {} }}", self.values, op_str)
    }
}

impl Solution {
    pub fn init() -> Self {
        let mut lines = Vec::new();
        for line in read_to_string("inputs/day6.txt").unwrap().lines() {
            lines.push(line.to_string());
        }

        // Initialize the problems
        let mut problems = vec![];
        let mut ranges = vec![];
        let mut start: isize = -1;
        for (i, c) in lines[lines.len()-1].chars().enumerate() {
            if let Ok(operator) = c.try_into() {
                problems.push(Problem::new(operator));
                // Push the previous range, if any
                if start != -1 {
                    ranges.push((start as usize, (i-1) as usize)); // i-1 exclusive, and there is a whitespace
                } 
                start = i as isize;
            }
        }
        ranges.push((start as usize, lines[lines.len()-1].len())); // Last range
        
        // Add the values
        for line in lines[..lines.len()-1].iter() {
            for (i, (start, end) )in ranges.iter().enumerate() {
                let value = line[*start..*end].to_string();
                problems[i].add_value(value);
            }
        }


        Self {
            problems,
        }
    }

    fn part1(&mut self) -> T {
        self.problems.iter().map(|p| p.solve_part1()).sum()
    }

    fn part2(&mut self) -> T {
        self.problems.iter().map(|p| p.solve_part2()).sum()
    }

    pub fn solve(&mut self) {
        println!("========= DAY 6 ========");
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
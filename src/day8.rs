use std::collections::{BTreeMap, HashMap};
use std::fs::read_to_string;
use std::io::{self, Write};

#[allow(unused_imports)]
use itertools::Itertools;
pub type T = i64;
pub type DistanceT = i64;

pub struct Solution {
    boxes: Vec<JunctionBox>,
    distances: BTreeMap<DistanceT, (usize, usize)>,
    circuits: HashMap<usize, Vec<usize>>,
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    x: T,
    y: T,
    z: T,
}
impl Position {
    fn new(x: T, y: T, z: T) -> Self {
        Self { x, y, z }
    }
    fn distance_to(&self, other: &Self) -> DistanceT {
        let dx = (other.x - self.x) as DistanceT;
        let dy = (other.y - self.y) as DistanceT;
        let dz = (other.z - self.z) as DistanceT;
        (100_000 * (dx * dx + dy * dy + dz * dz)).isqrt()
    }
}
impl From<&str> for Position {
    fn from(value: &str) -> Self {
        let (x, y, z) = value.split(',').map(|s| s.parse::<T>().unwrap()).collect_tuple().unwrap();
        Self { x, y, z }
    }
}

#[derive(Clone, Debug)]
pub struct JunctionBox {
    position: Position,
    circuit: usize,
}
impl JunctionBox {
    fn new(circuit: usize, line: &str) -> Self {
        Self {
            position: line.into(),
            circuit,
        }
    }
}

impl Solution {
    pub fn init() -> Self {
        let mut boxes: Vec<JunctionBox> = Vec::new();
        let mut circuits = HashMap::new();
        let mut distances = BTreeMap::new();
        for (i, line) in read_to_string("inputs/day8.txt").unwrap().lines().enumerate() {
            let new_box = JunctionBox::new(i, line);
            for other_box in &boxes {
                let distance = new_box.position.distance_to(&other_box.position);
                distances.insert(distance, (new_box.circuit, other_box.circuit));
            }
            boxes.push(new_box);
            circuits.insert(i, vec![i]);
        }


        Self {
            boxes,
            distances,
            circuits,
        }
    }

    fn part1(&mut self) -> usize {
        for (_distance, (i, j)) in self.distances.iter().take(1000) {
            let circuit_i = self.boxes[*i].circuit;
            let circuit_j = self.boxes[*j].circuit;
            if circuit_i == circuit_j {
                continue;
            }

            // If they are different, merge the circuits j into i 
            let box_j_list = self.circuits.remove(&circuit_j).unwrap();
            for box_j in &box_j_list {
                self.boxes[*box_j].circuit = circuit_i;
            }
            self.circuits.get_mut(&circuit_i).unwrap().extend(box_j_list);
        }

        self.circuits.values().map(|v| v.len()).sorted().rev().take(3).product::<usize>()
    }

    fn part2(&mut self) -> T {
        for (_distance, (i, j)) in self.distances.iter().skip(1000) {
            let circuit_i = self.boxes[*i].circuit;
            let circuit_j = self.boxes[*j].circuit;
            if circuit_i == circuit_j {
                continue;
            }

            // If they are different, merge the circuits j into i 
            let box_j_list = self.circuits.remove(&circuit_j).unwrap();
            for box_j in &box_j_list {
                self.boxes[*box_j].circuit = circuit_i;
            }
            self.circuits.get_mut(&circuit_i).unwrap().extend(box_j_list);

            // Keep merging until there is only one circuit
            if self.circuits.len() == 1 {
                return self.boxes[*i].position.x * self.boxes[*j].position.x;
            }
        }
        0
    }

    pub fn solve(&mut self) {
        println!("========= DAY 8 ========");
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
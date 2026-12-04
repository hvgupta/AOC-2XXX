use std::collections::HashMap;
use std::println;

use crate::file_reader::FileLineIterator;
use crate::solver_traits::DaySolution;

fn char_at(cur_string: &String, idx: usize) -> char {
    cur_string.chars().nth(idx).unwrap()
}

pub struct Solution {
    barcodes: Vec<String>,
}
impl Solution {}

impl DaySolution<u32, u32> for Solution {
    fn new(file: FileLineIterator) -> Self {
        Self {
            barcodes: file.lines().clone(),
        }
    }

    fn part1(&self) -> Result<u32, ()> {
        let mut total_cost = 0u32;

        for barcode in &self.barcodes {
            let n = barcode.len();
            let mut l: usize = 0;
            let mut change: usize = 1;
            let mut prev_assign: HashMap<usize, char> = HashMap::new();

            for r in 1..n {
                let char_l = char_at(barcode, l);
                let char_r = char_at(barcode, r);
                if char_r != '?' {
                    if (char_l != '?' && char_l != char_r)
                        || prev_assign.get(&l).is_some_and(|&prev| prev != char_r)
                    {
                        change = if prev_assign.get(&l).is_some_and(|&prev| prev != char_r) {
                            r - 1
                        } else {
                            r + 1
                        };
                        l = 0;
                        prev_assign = HashMap::new();
                        continue;
                    }
                } else if char_l != '?' {
                    prev_assign.insert(r, char_l);
                } else if prev_assign.contains_key(&l) {
                    prev_assign.insert(r, prev_assign[&l]);
                }
                l += 1;
            }

            total_cost += (change) as u32;
            println!("{} has min {}", barcode, change);
        }

        Ok(total_cost)
    }

    fn part2(&self) -> Result<u32, ()> {
        Ok(0u32)
    }
}

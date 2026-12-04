use std::collections::HashMap;

use crate::file_reader::FileLineIterator;
use crate::library::char_at;
use crate::solver_traits::DaySolution;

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
            let mut r: usize = 1;
            let mut change: usize = 1;
            let mut prev_assign: HashMap<usize, char> = HashMap::new();

            while r < n {
                let char_l = char_at(barcode, l);
                let char_r = char_at(barcode, r);
                if char_r != '?' {
                    if (char_l != '?' && char_l != char_r)
                        || prev_assign.get(&l).is_some_and(|&prev| prev != char_r)
                    {
                        change += 1;
                        l = 0;
                        r = change;
                        prev_assign.clear();
                        continue;
                    }
                } else if char_l != '?' {
                    prev_assign.insert(r, char_l);
                } else if let Some(&prev) = prev_assign.get(&l) {
                    prev_assign.insert(r, prev);
                }

                l += 1;
                r += 1;
            }

            total_cost += change as u32;
        }

        Ok(total_cost)
    }

    fn part2(&self) -> Result<u32, ()> {
        let barcode = self.barcodes.join("");

        let n = barcode.len();
        let mut l: usize = 0;
        let mut r: usize = 1;
        let mut change: u32 = 1;
        let mut prev_assign: HashMap<usize, char> = HashMap::new();

        while r < n {
            let char_l = char_at(&barcode, l);
            let char_r = char_at(&barcode, r);
            if char_r != '?' {
                if (char_l != '?' && char_l != char_r)
                    || prev_assign.get(&l).is_some_and(|&prev| prev != char_r)
                {
                    change += 1;
                    l = 0;
                    r = change as usize;
                    prev_assign.clear();
                    continue;
                }
            } else if char_l != '?' {
                prev_assign.insert(r, char_l);
            } else if let Some(&prev) = prev_assign.get(&l) {
                prev_assign.insert(r, prev);
            }

            l += 1;
            r += 1;
        }

        Ok(change)
    }
}

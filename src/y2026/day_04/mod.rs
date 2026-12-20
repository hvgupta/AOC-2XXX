use std::io::Error;

use crate::file_reader::FileLineIterator;
use crate::solver_traits::DaySolution;

pub struct Solution {
    barcodes: Vec<String>,
}

impl Solution {
    fn min_period(barcode: &str) -> u32 {
        let chars: Vec<char> = barcode.chars().collect();
        let n = chars.len();
        if n <= 1 {
            return n as u32;
        }

        let mut l: usize = 0;
        let mut r: usize = 1;
        let mut change: usize = 1;
        let mut assigned = chars.clone();

        while r < n {
            let char_l = assigned[l];
            let char_r = chars[r];

            if char_r != '?' {
                if char_l != '?' && char_l != char_r {
                    change += 1;
                    l = 0;
                    r = change;
                    assigned.copy_from_slice(&chars);
                    continue;
                }
                assigned[l] = char_r;
                assigned[r] = char_r;
            } else {
                assigned[r] = char_l;
            }

            l += 1;
            r += 1;
        }

        change as u32
    }
}

impl DaySolution<u32, u32> for Solution {
    type Error = ();
    type PartError = Error;
    fn new(file: FileLineIterator) -> Result<Self, ()> {
        Ok(Self {
            barcodes: file.lines().clone(),
        })
    }

    fn part1(&self) -> Result<u32, Error> {
        let total_cost = self
            .barcodes
            .iter()
            .map(|barcode| Self::min_period(barcode))
            .sum();

        Ok(total_cost)
    }

    fn part2(&self) -> Result<u32, Error> {
        let combined = self.barcodes.join("");
        Ok(Self::min_period(&combined))
    }
}

use std::io::Error;

use crate::file_reader::FileLineIterator;
use crate::solver_traits::DaySolution;

/*
    (-b + sqrt(b^2-4ac))/2a
*/

fn get_same_as(cur_num: u64) -> u64 {
    let step = (-1f32 + ((1 + 8 * cur_num) as f32).sqrt()) / 2f32;
    let start = step.ceil() as u64;

    (start * (start + 1)) / 2 - cur_num + start
}

pub struct Solution {
    seed: String,
    start: u16,
    length: u16,
}
impl Solution {
    fn sol(&self, start: u64) -> Result<String, Error> {
        let mut cur_range: Vec<u64> = (start..(start + (self.length as u64))).collect();
        let seed_length = self.seed.len() as u64;

        for range_idx in 0..(self.length as usize) {
            let mut cur_val = cur_range[range_idx];
            while cur_val > seed_length {
                cur_val = get_same_as(cur_val - seed_length);
            }
            cur_range[range_idx] = cur_val;
        }

        Ok(cur_range
            .iter()
            .map(|&idx| self.seed.as_bytes()[(idx - 1) as usize] as char)
            .collect())
    }
}
impl DaySolution<String, String> for Solution {
    type Error = String;
    type PartError = Error;
    fn new(file: FileLineIterator) -> Result<Solution, String> {
        let lines = file.lines();

        let seed = lines
            .get(0)
            .and_then(|l| l.strip_prefix("Seed: "))
            .ok_or_else(|| "Missing or invalid 'Seed: ' line".to_string())?
            .to_owned();

        let start = lines
            .get(1)
            .and_then(|l| l.strip_prefix("Password start: "))
            .ok_or_else(|| "Missing 'Password start: ' line".to_string())?
            .parse::<u16>()
            .map_err(|e| format!("Invalid Password start: {}", e))?;

        let length = lines
            .get(2)
            .and_then(|l| l.strip_prefix("Password length: "))
            .ok_or_else(|| "Missing 'Password length: ' line".to_string())?
            .parse::<u16>()
            .map_err(|e| format!("Invalid Password length: {}", e))?;

        Ok(Self {
            seed,
            start,
            length,
        })
    }

    fn part1(&self) -> Result<String, Error> {
        self.sol(self.start as u64)
    }

    fn part2(&self) -> Result<String, Error> {
        self.sol(self.start as u64 + 100000000000000)
    }
}

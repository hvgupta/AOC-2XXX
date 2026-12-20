use std::collections::HashMap;
use std::io::Error;
use std::vec;

use crate::file_reader::FileLineIterator;
use crate::solver_traits::DaySolution;

pub struct Solution {
    tracker: HashMap<u16, u16>,
}

impl DaySolution<u32, u32> for Solution {
    type Error = ();
    type PartError = Error;
    fn new(items: FileLineIterator) -> Result<Self, ()> {
        let mut tracker: HashMap<u16, u16> = HashMap::new();
        for item in items.lines() {
            let cur_item_id = item.parse::<u16>().unwrap();
            *tracker.entry(cur_item_id).or_insert(0) += 1;
        }

        Ok(Self { tracker })
    }

    fn part1(&self) -> Result<u32, Error> {
        let mut most_common = vec![0, 0, 0];
        for (key, val) in &self.tracker {
            if most_common[0] == 0 {
                most_common[0] = *key;
                continue;
            } else if most_common[1] == 0 {
                most_common[1] = *key;
                continue;
            } else if most_common[2] == 0 {
                most_common[2] = *key;
                continue;
            }
            let smallest_idx: u16 = if self.tracker[&most_common[0]] < self.tracker[&most_common[1]]
                && self.tracker[&most_common[0]] < self.tracker[&most_common[2]]
            {
                0
            } else if self.tracker[&most_common[1]] < self.tracker[&most_common[2]] {
                1
            } else {
                2
            };

            if *val < self.tracker[&most_common[smallest_idx as usize]] {
                continue;
            }
            most_common[smallest_idx as usize] = *key;
        }

        Ok((most_common[0] as u32) * (most_common[1] as u32) * (most_common[2] as u32))
    }

    fn part2(&self) -> Result<u32, Error> {
        let mut least_common = vec![0, 0, 0];
        for (key, val) in &self.tracker {
            if least_common[0] == 0 {
                least_common[0] = *key;
                continue;
            } else if least_common[1] == 0 {
                least_common[1] = *key;
                continue;
            } else if least_common[2] == 0 {
                least_common[2] = *key;
                continue;
            }
            let smallest_idx: u16 = if self.tracker[&least_common[0]]
                > self.tracker[&least_common[1]]
                && self.tracker[&least_common[0]] > self.tracker[&least_common[2]]
            {
                0
            } else if self.tracker[&least_common[1]] > self.tracker[&least_common[2]] {
                1
            } else {
                2
            };

            if *val > self.tracker[&least_common[smallest_idx as usize]] {
                continue;
            }
            least_common[smallest_idx as usize] = *key;
        }

        Ok((least_common[0] as u32) * (least_common[1] as u32) * (least_common[2] as u32))
    }
}

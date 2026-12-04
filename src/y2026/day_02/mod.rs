use std::collections::HashMap;

use crate::file_reader::FileLineIterator;
use crate::solver_traits::DaySolution;

fn char_at(cur_str: &'static str, idx: usize) -> char {
    cur_str.chars().nth(idx).unwrap()
}

pub struct Solution {
    waypoint_id: HashMap<char, u32>,
    waypoint: String,
}

impl DaySolution<u32, u32> for Solution {
    fn new(lines: FileLineIterator) -> Self {
        Self {
            waypoint_id: HashMap::from([
                ('r', 0),
                ('o', 1),
                ('y', 2),
                ('g', 3),
                ('b', 4),
                ('v', 5),
            ]),
            waypoint: lines.lines()[0].to_string(),
        }
    }

    fn part1(&self) -> Result<u32, ()> {
        let mut dist: u32 = 0;
        let mut prev_char: char = 'r';
        for chara in self.waypoint.chars() {
            if prev_char == chara {
                dist += 6;
                continue;
            }
            dist += ((self.waypoint_id[&chara] as i32 - self.waypoint_id[&prev_char] as i32) + 6)
                as u32
                % 6;
            prev_char = chara;
        }

        Ok(dist)
    }

    fn part2(&self) -> Result<u32, ()> {
        let waypoint: &'static str = "roygbv";
        let mut dist: u32 = 6u32;
        let mut tracker: HashMap<char, u32> = HashMap::new();
        for chara in self.waypoint.chars() {
            *tracker.entry(chara).or_insert(0) += 1;
        }
        let mut cur_idx = 0i32;

        loop {
            dist = ((dist as i32)
                + (tracker[&char_at(waypoint, cur_idx as usize)] as i32 - 1i32) * 6i32)
                as u32;
            let prev_idx = cur_idx;
            cur_idx = (prev_idx + 5) % 6;

            while prev_idx != cur_idx {
                if tracker.contains_key(&char_at(waypoint, cur_idx as usize)) {
                    break;
                }
                cur_idx = (cur_idx + 5) % 6;
            }
            if cur_idx == 0 {
                break;
            }
            dist += (((cur_idx - prev_idx) + 6) % 6) as u32;
        }

        Ok(dist)
    }
}

use core::fmt;
use std::error::Error;
use std::fmt::Display;

use crate::file_reader::FileLineIterator;
use crate::solver_traits::DaySolution;

const LOCK_MOD: i32 = 100;

fn mod_format(num: i32) -> i32 {
    ((num % LOCK_MOD) + LOCK_MOD) % LOCK_MOD
}
#[derive(Debug)]
pub enum Day1Error {
    NotLorR,
}
impl Display for Day1Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Day1Error::NotLorR => write!(f, "gotten things other than L or R"),
        }
    }
}
impl Error for Day1Error {}

pub struct Solution {
    rotations: FileLineIterator,
}
impl DaySolution<u32, u32> for Solution {
    type Error = ();
    type PartError = Day1Error;

    fn new(rotations: FileLineIterator) -> Result<Solution, ()> {
        Ok(Self { rotations })
    }

    fn part1(&self) -> Result<u32, Day1Error> {
        let mut cur_num: i32 = 50;
        let mut zero_count: u32 = 0;

        for rotation in self.rotations.lines() {
            let (dir, num) = rotation.split_at(1);
            let num = num.parse::<i32>().unwrap();
            cur_num = mod_format(match dir {
                "L" => cur_num - num,
                "R" => cur_num + num,
                _ => return Err(Day1Error::NotLorR),
            });

            zero_count += (cur_num == 0) as u32;
        }

        Ok(zero_count)
    }

    fn part2(&self) -> Result<u32, Day1Error> {
        let mut cur_num: i32 = 50;
        let mut zero_found: u32 = 0;

        for rotation in self.rotations.lines() {
            let (dir, num) = rotation.split_at(1);
            let num = num.parse::<i32>().unwrap();

            let new_cur_num = match dir {
                "L" => cur_num - num,
                "R" => cur_num + num,
                _ => return Err(Day1Error::NotLorR),
            };
            let mut zero_increment = (new_cur_num.abs() / LOCK_MOD) as u32;
            if new_cur_num <= 0 && cur_num > 0 {
                zero_increment += 1;
            }

            zero_found += zero_increment;
            cur_num = mod_format(new_cur_num);
        }

        Ok(zero_found)
    }
}

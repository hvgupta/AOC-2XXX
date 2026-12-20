use crate::file_reader::FileLineIterator;
use crate::solver_traits::DaySolution;

const LOCK_MOD: i32 = 100;

fn mod_format(num: i32) -> i32 {
    ((num % LOCK_MOD) + LOCK_MOD) % LOCK_MOD
}

pub struct Solution {
    rotations: FileLineIterator,
}

impl DaySolution<u32, u32> for Solution {
    type Error = ();
    fn new(rotations: FileLineIterator) -> Result<Solution, ()> {
        Ok(Self { rotations })
    }

    fn part1(&self) -> Result<u32, ()> {
        let mut cur_num: i32 = 50;
        let mut zero_count: u32 = 0;

        for rotation in self.rotations.lines() {
            let (dir, num) = rotation.split_at(1);
            let num = num.parse::<i32>().unwrap();
            cur_num = mod_format(match dir {
                "L" => cur_num - num,
                "R" => cur_num + num,
                _ => return Err(()),
            });

            zero_count += (cur_num == 0) as u32;
        }

        Ok(zero_count)
    }

    fn part2(&self) -> Result<u32, ()> {
        let mut cur_num: i32 = 50;
        let mut zero_found: u32 = 0;

        for rotation in self.rotations.lines() {
            let (dir, num) = rotation.split_at(1);
            let num = num.parse::<i32>().unwrap();

            let new_cur_num = match dir {
                "L" => cur_num - num,
                "R" => cur_num + num,
                _ => return Err(()),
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

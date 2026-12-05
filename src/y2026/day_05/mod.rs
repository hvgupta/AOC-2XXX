use std::collections::{HashSet, VecDeque};
use std::ops::Div;
use std::format;

use crate::file_reader::FileLineIterator;
use crate::solver_traits::DaySolution;

#[derive(Debug)]
enum Operation {
    MultAdd { multadd_num: u32 },
    MultNum { mult_num: u32 },
    DivNum { div_num: u32 },
    ConvTo { from: u32, to: u32 },
    ToOct,
    BKSP,
}
impl Operation {
    fn new(input_string: &String) -> Option<Operation> {
        if input_string == "[oct]" {
            return Some(Self::ToOct);
        } else if input_string == "[bksp]" {
            return Some(Self::BKSP);
        } else if let Some(idx) = input_string.find("->") {
            return Some(Self::ConvTo {
                from: input_string[1..idx].parse::<u32>().ok()?,
                to: input_string[idx + 2..input_string.len() - 1]
                    .parse::<u32>()
                    .ok()?,
            });
        } else if let Some(idx) = input_string.find("/") {
            return Some(Self::DivNum {
                div_num: input_string[idx + 1..input_string.len() - 1]
                    .parse::<u32>()
                    .ok()?,
            });
        } else if let Some(idx) = input_string.find("*") {
            return Some(Self::MultNum {
                mult_num: input_string[idx + 1..input_string.len() - 1]
                    .parse::<u32>()
                    .ok()?,
            });
        }

        Some(Self::MultAdd {
            multadd_num: input_string[1..input_string.len() - 1]
                .parse::<u32>()
                .ok()?,
        })
    }

    fn apply(&self, num: u32) -> u32 {
        match self {
            Self::MultAdd { multadd_num } => num * 10 + multadd_num,
            Self::MultNum { mult_num } => num * mult_num,
            Self::DivNum { div_num } => num.div(div_num),
            Self::ConvTo { from, to } => format!("{}", num)
                .replace(&format!("{}", from), &format!("{}", to))
                .parse()
                .unwrap(),
            Self::ToOct => format!("{:o}", num).parse().unwrap(),
            Self::BKSP => num.div(10),
        }
    }
}

pub struct Solution {
    all_ops: Vec<Operation>,
}

impl DaySolution<u64, u64> for Solution {
    fn new(file: FileLineIterator) -> Self {
        let mut ops: Vec<Operation> = Vec::new();
        let op_string = &file.lines()[0];
        for op in op_string.split(" ") {
            ops.push(Operation::new(&op.to_string()).unwrap());
        }

        Self { all_ops: ops }
    }

    fn part1(&self) -> Result<u64, ()> {
        let mut seen: HashSet<u32> = HashSet::new();
        let mut queue: VecDeque<(u32, u8)> = VecDeque::new();

        let mut total_sum: u64 = 0;

        queue.push_back((0, 0));
        while !queue.is_empty() {
            let Some((cur_num, depth)) = queue.pop_front() else {
                return Err(());
            };

            if seen.contains(&cur_num) {
                continue;
            }
            seen.insert(cur_num);
            total_sum += cur_num as u64;

            if depth == 3 {
                continue;
            }

            for op in &self.all_ops {
                queue.push_back((op.apply(cur_num), depth + 1));
            }
        }

        Ok(total_sum)
    }

    fn part2(&self) -> Result<u64, ()> {
        let mut seen: HashSet<u32> = HashSet::new();
        let mut queue: VecDeque<u32> = VecDeque::new();

        let mut total_sum: u64 = 0;

        queue.push_back(0);
        while !queue.is_empty() {
            let Some(cur_num) = queue.pop_front() else {
                return Err(());
            };

            if seen.contains(&cur_num) {
                continue;
            }
            seen.insert(cur_num);
            total_sum += cur_num as u64;

            for op in &self.all_ops {
                let new_num = op.apply(cur_num);
                if new_num > 9999 {
                    continue;
                }
                queue.push_back(new_num);
            }
        }

        Ok(total_sum)
    }
}

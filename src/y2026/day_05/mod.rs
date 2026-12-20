use std::collections::{HashSet, VecDeque};
use std::io::Error;

use crate::file_reader::FileLineIterator;
use crate::solver_traits::DaySolution;

#[derive(Debug)]
enum Operation {
    MultAdd { multadd_num: u32 },
    MultNum { mult_num: u32 },
    DivNum { div_num: u32 },
    ConvTo { from: u32, to: u32 },
    ToOct,
    Bksp,
}

impl Operation {
    fn parse(input: &str) -> Option<Self> {
        match input {
            "[oct]" => return Some(Self::ToOct),
            "[bksp]" => return Some(Self::Bksp),
            _ => {}
        }

        let inner = input.strip_prefix('[')?.strip_suffix(']')?;

        if let Some((lhs, rhs)) = inner.split_once("->") {
            return Some(Self::ConvTo {
                from: lhs.parse().ok()?,
                to: rhs.parse().ok()?,
            });
        }
        if let Some((_, rhs)) = inner.split_once('/') {
            return Some(Self::DivNum {
                div_num: rhs.parse().ok()?,
            });
        }
        if let Some((_, rhs)) = inner.split_once('*') {
            return Some(Self::MultNum {
                mult_num: rhs.parse().ok()?,
            });
        }

        Some(Self::MultAdd {
            multadd_num: inner.parse().ok()?,
        })
    }

    fn apply(&self, num: u32) -> u32 {
        match *self {
            Self::MultAdd { multadd_num } => num * 10 + multadd_num,
            Self::MultNum { mult_num } => num * mult_num,
            Self::DivNum { div_num } => num / div_num,
            Self::ConvTo { from, to } => num
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .unwrap(),
            Self::ToOct => format!("{num:o}").parse().unwrap(),
            Self::Bksp => num / 10,
        }
    }
}

pub struct Solution {
    all_ops: Vec<Operation>,
}

impl Solution {
    fn bfs<F>(&self, mut allow_next: F) -> u64
    where
        F: FnMut(u32, u8) -> bool,
    {
        let mut seen = HashSet::new();
        let mut queue = VecDeque::from([(0_u32, 0_u8)]);
        let mut total_sum = 0_u64;

        while let Some((cur_num, depth)) = queue.pop_front() {
            if !seen.insert(cur_num) {
                continue;
            }
            total_sum += u64::from(cur_num);

            let next_depth = depth + 1;
            for op in &self.all_ops {
                let next_num = op.apply(cur_num);
                if allow_next(next_num, next_depth) {
                    queue.push_back((next_num, next_depth));
                }
            }
        }

        total_sum
    }
}

impl DaySolution<u64, u64> for Solution {
    type Error = ();
    type PartError = Error;
    fn new(file: FileLineIterator) -> Result<Self, ()> {
        let all_ops = file.lines()[0]
            .split_whitespace()
            .map(|token| Operation::parse(token).unwrap())
            .collect();

        Ok(Self { all_ops })
    }

    fn part1(&self) -> Result<u64, Error> {
        Ok(self.bfs(|_, next_depth| next_depth <= 3))
    }

    fn part2(&self) -> Result<u64, Error> {
        Ok(self.bfs(|next_num, _| next_num <= 9999))
    }
}

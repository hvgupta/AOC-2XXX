use std::io::Error;

use crate::file_reader::FileLineIterator;
use crate::solver_traits::DaySolution;

pub struct Solution {
    ranges: Vec<(String, String)>,
}

impl Solution {
    fn count_num_repeats(&self, start: &String, end: &String, repeats: usize) -> u64 {
        let mut id_sum: u64 = 0;

        let start_first_half_digits = self.conv_first_nth_to_num(start, start.len() / repeats);
        let end_first_half_digits = self.conv_first_nth_to_num(end, (end.len() / repeats) + 1);

        let start_num = start.parse::<u64>().unwrap();
        let end_num = end.parse::<u64>().unwrap();

        for number in start_first_half_digits..=end_first_half_digits {
            let number_str = number.to_string().repeat(repeats);
            if number_str.len() == 0 {
                continue;
            }

            let number_val = match number_str.parse::<u64>() {
                Ok(val) => val,
                Err(_) => continue,
            };

            if number_val < start_num || number_val > end_num {
                continue;
            }

            id_sum += number_val;
        }

        id_sum
    }

    fn conv_first_nth_to_num(&self, s: &str, until: usize) -> u64 {
        s.chars()
            .take(until)
            .fold(0u64, |acc, c| acc * 10 + c.to_digit(10).unwrap() as u64)
    }

    fn is_invalid_id(&self, num: u64) -> bool {
        let s = num.to_string();
        let len = s.len();

        // Try all possible pattern lengths
        for pattern_len in 1..=len / 2 {
            if len % pattern_len != 0 {
                continue;
            }

            let pattern = &s[0..pattern_len];
            let repeats = len / pattern_len;

            // Check if whole string is pattern repeated
            if pattern.repeat(repeats) == s {
                return true;
            }
        }

        false
    }
}

impl DaySolution<u64, u64> for Solution {
    type Error = ();
    type PartError = Error;

    fn new(lines: FileLineIterator) -> Result<Self, ()> {
        let first_line = &lines.lines()[0];
        let ranges = first_line
            .split(',')
            .map(|r| {
                let mut range = r.split('-');
                let (start, end) = (range.next().unwrap(), range.next().unwrap());
                (start.to_string(), end.to_string())
            })
            .collect();

        Ok(Self { ranges })
    }

    fn part1(&self) -> Result<u64, Error> {
        let mut id_sum: u64 = 0;

        for (start, end) in &self.ranges {
            id_sum += self.count_num_repeats(start, end, 2);
        }
        Ok(id_sum)
    }

    fn part2(&self) -> Result<u64, Error> {
        let mut sum: u64 = 0;

        for (start_str, end_str) in &self.ranges {
            let start: u64 = start_str.parse().unwrap();
            let end: u64 = end_str.parse().unwrap();

            for num in start..=end {
                if self.is_invalid_id(num) {
                    sum += num;
                }
            }
        }

        Ok(sum)
    }
}

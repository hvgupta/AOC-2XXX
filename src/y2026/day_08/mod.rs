use crate::file_reader::FileLineIterator;
use crate::solver_traits::DaySolution;

/*
    (-b + sqrt(b^2-4ac))/2a
*/

fn get_same_as(cur_num: u16) -> (u16, u16) {
    let step = (-1f32 + ((1 + 8 * cur_num) as f32).sqrt()) / 2f32;
    let start = step.floor() as u16;

    (start, cur_num - (start * start + start) / 2)
}

pub struct Solution {
    seed: String,
    start: u16,
    length: usize,
}
impl DaySolution<String, String> for Solution {
    type Error = String;
    fn new(file: FileLineIterator) -> Result<Solution, String> {
        let lines = file.lines();

        let seed = lines
            .get(0)
            .and_then(|l| l.strip_prefix("Seeds: "))
            .ok_or_else(|| "Missing or invalid 'Seeds: ' line".to_string())?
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
            .parse::<usize>()
            .map_err(|e| format!("Invalid Password length: {}", e))?;

        Ok(Self {
            seed,
            start,
            length,
        })
    }

    fn part1(&self) -> Result<String, String> {
        let target_len = self.length as usize;
        let mut valid_until = 0usize;
        let mut password = String::with_capacity(target_len);
        let seed_bytes = self.seed.as_bytes();
        let mut seed_idx = 0usize;

        let mut cur_num = self.start;

        while password.len() < target_len {
            if password.len() <= valid_until {
                let &ch = seed_bytes
                    .get(seed_idx)
                    .ok_or_else(|| "seed accessed out of idx".to_string())?;
                password.push(ch as char);
                seed_idx += 1;
            } else {
                let (step, offset) =
                    get_same_as(((cur_num as i16) - (self.seed.len() as i16)) as u16);
                
            }
        }

        Ok("".to_owned())
    }

    fn part2(&self) -> Result<String, ()> {
        Ok("".to_owned())
    }
}

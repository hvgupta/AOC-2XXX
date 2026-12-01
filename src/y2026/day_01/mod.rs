use std::collections::HashMap;
use std::{println, vec};

use crate::file_reader::FileLineIterator;
use crate::utils::part_output;

pub fn run(part: u8) -> String {
    let items = FileLineIterator::new("src/y2026/day_01/input.txt").unwrap();

    return match part {
        1 => part_output(get_most_common_mult, part, &items),
        2 => part_output(get_least_common_mult, part, &items),
        _ => "Bug lol".to_string(), // 2 =>
    };
}

fn get_most_common_mult(items: &FileLineIterator) -> Result<u32, ()> {
    let mut tracker: HashMap<u16, u16> = HashMap::new();
    for item in items.lines() {
        let cur_item_id = item.parse::<u16>().unwrap();
        *tracker.entry(cur_item_id).or_insert(0) += 1;
    }

    let mut most_common = vec![0, 0, 0];
    for (key, val) in &tracker {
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
        let smallest_idx: u16 = if tracker[&most_common[0]] < tracker[&most_common[1]]
            && tracker[&most_common[0]] < tracker[&most_common[2]]
        {
            0
        } else if tracker[&most_common[1]] < tracker[&most_common[2]] {
            1
        } else {
            2
        };

        if *val < tracker[&most_common[smallest_idx as usize]] {
            continue;
        }
        most_common[smallest_idx as usize] = *key;
    }
    println!("{:?}", most_common);
    Ok((most_common[0] as u32)*(most_common[1] as u32)*(most_common[2] as u32))
}

fn get_least_common_mult(items: &FileLineIterator) -> Result<u32, ()> {
    let mut tracker: HashMap<u16, u16> = HashMap::new();
    for item in items.lines() {
        let cur_item_id = item.parse::<u16>().unwrap();
        *tracker.entry(cur_item_id).or_insert(0) += 1;
    }

    let mut least_common = vec![0, 0, 0];
    for (key, val) in &tracker {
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
        let smallest_idx: u16 = if tracker[&least_common[0]] > tracker[&least_common[1]]
            && tracker[&least_common[0]] > tracker[&least_common[2]]
        {
            0
        } else if tracker[&least_common[1]] > tracker[&least_common[2]] {
            1
        } else {
            2
        };

        if *val > tracker[&least_common[smallest_idx as usize]] {
            continue;
        }
        least_common[smallest_idx as usize] = *key;
    }
    println!("{:?}", least_common);
    Ok((least_common[0] as u32)*(least_common[1] as u32)*(least_common[2] as u32))
}


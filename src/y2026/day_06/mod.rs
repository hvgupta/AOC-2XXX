use std::collections::{HashMap, VecDeque};
use std::println;

use crate::file_reader::FileLineIterator;
use crate::solver_traits::DaySolution;

pub struct Solution {
    connections: HashMap<u16, Vec<u16>>,
}


impl DaySolution<u16, (i16, i16)> for Solution {
    fn new(file: FileLineIterator) -> Self {
        let mut connections: HashMap<u16, Vec<u16>> = HashMap::new();
        for line in file.lines() {
            let Some((lhs, rhs)) = line.split_once("-") else {
                println!("something has gone wrong");
                continue;
            };
            let Ok(lhs_parsed) = lhs.parse::<u16>() else {
                println!("the parsing has gone wrong");
                continue;
            };
            let rhs_splitted = rhs
                .split(",")
                .map(|s| s.parse().unwrap())
                .collect::<Vec<u16>>();
            for rhs in &rhs_splitted {
                connections.entry(lhs_parsed).or_default().push(*rhs);
                connections.entry(*rhs).or_default().push(lhs_parsed);
            }
        }

        Self { connections }
    }

    fn part1(&self) -> Result<u16, ()> {
        let corners = self
            .connections
            .iter()
            .filter(|(_, v)| v.len() == 2)
            .map(|(&k, _)| k)
            .collect::<Vec<u16>>();

        let mut queue: VecDeque<(u16, u32)> = VecDeque::from(
            corners
                .iter()
                .map(|&c| (c, 0u32))
                .collect::<Vec<(u16, u32)>>(),
        );

        let mut seen_dist_map: HashMap<u16, u32> = HashMap::new();
        let mut same_dist_count: HashMap<u16, u8> = HashMap::new();

        while !queue.is_empty() {
            let Some((item, dist)) = queue.pop_front() else {
                println!("this should never happen, please buy bitcoin");
                continue;
            };
            if let Some(&seen_dist) = seen_dist_map.get(&item)
                && let Some(dist_count) = same_dist_count.get_mut(&item)
            {
                if seen_dist == dist && *dist_count == 3 {
                    return Ok(item);
                } else if seen_dist == dist {
                    (*dist_count) += 1;
                }
                continue;
            }
            seen_dist_map.insert(item, dist);
            same_dist_count.insert(item, 1);

            for &neighbour in self.connections.get(&item).into_iter().flatten() {
                queue.push_back((neighbour, dist + 1));
            }
        }

        Err(())
    }

    fn part2(&self) -> Result<(i16, i16), ()> {
        let point1 = (47i16, 30i16);
        let point2 = (29i16, 59i16);

        let mut point1_dydx_lookup: HashMap<u16, (i16, i16)> = HashMap::new();
        point1_dydx_lookup.insert(1, (0, 0));

        let mut point2_dydx_lookup: HashMap<u16, (i16, i16)> = HashMap::new();
        point2_dydx_lookup.insert(2, (0, 0));

        let mut queue: VecDeque<(u16, u16, i16, i16)> = VecDeque::new();
        queue.push_back((1,1,0,0));
        queue.push_back((2,1,0,0));

        while !queue.is_empty() {
            let Some((cur_id, from_id, dx, dy)) = queue.pop_front() else {
                println!("some error has happened");
                continue;
            };
        }

        Err(())
    }
}

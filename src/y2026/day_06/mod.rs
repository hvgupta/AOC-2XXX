use std::collections::{HashMap, HashSet, VecDeque};
use std::{println, vec};

use num::integer::Roots;

use crate::file_reader::FileLineIterator;
use crate::solver_traits::DaySolution;

fn insert_edges(
    adjacency_map: &HashMap<u16, Vec<u16>>,
    corner: u16,
    grid: &mut Vec<Vec<u16>>,
    side_length: u16,
) -> (HashSet<u16>, HashMap<u16, usize>, HashMap<u16, usize>) {
    let mut edge_queue: VecDeque<(u16, (usize, usize), char)> = VecDeque::new();
    let mut seen_edge: HashSet<u16> = HashSet::new();

    let mut col_lookup: HashMap<u16, usize> = HashMap::new();
    let mut row_lookup: HashMap<u16, usize> = HashMap::new();

    seen_edge.insert(corner);

    let mut cur = (0usize, 1usize);
    let mut cur_dir = 'r';
    for neighbour in adjacency_map.get(&corner).unwrap() {
        edge_queue.push_back((*neighbour, cur, cur_dir));
        cur = (1usize, 0usize);
        cur_dir = 'd';
    }

    while !edge_queue.is_empty() {
        let Some((edge_id, edge_loc, dir)) = edge_queue.pop_front() else {
            println!("something has gone wrong");
            continue;
        };
        if seen_edge.contains(&edge_id) {
            continue;
        }
        seen_edge.insert(edge_id);
        grid[edge_loc.0][edge_loc.1] = edge_id;
        col_lookup.insert(edge_id, edge_loc.1);
        row_lookup.insert(edge_id, edge_loc.0);

        for neighbour in adjacency_map.get(&edge_id).unwrap() {
            let neighbour_adjacency = adjacency_map[neighbour].len();
            if neighbour_adjacency == 4 {
                continue;
            }
            if seen_edge.contains(neighbour) {
                continue;
            }
            if dir == 'r' {
                if edge_loc.1 as u16 == side_length - 1 {
                    edge_queue.push_back((*neighbour, (1usize, edge_loc.1), 'd'));
                } else {
                    edge_queue.push_back((*neighbour, (edge_loc.0, edge_loc.1 + 1), dir));
                }
            } else {
                if edge_loc.0 as u16 == side_length - 1 {
                    edge_queue.push_back((*neighbour, (edge_loc.0, 1usize), 'r'));
                } else {
                    edge_queue.push_back((*neighbour, (edge_loc.0 + 1, edge_loc.1), 'd'));
                }
            }
        }
    }

    (seen_edge, col_lookup, row_lookup)
}

fn spiral_insert_inner_nodes(
    adjacency_map: &HashMap<u16, Vec<u16>>,
    corner: u16,
    grid: &mut Vec<Vec<u16>>,
    side_length: u16,
    seen_nodes: &mut HashSet<u16>,
) {
    let mut node_queue: VecDeque<(u16, (usize, usize), char)> = VecDeque::new();
    grid[1][1] = corner;

    seen_nodes.insert(corner);
    for neighbour in adjacency_map.get(&corner).unwrap() {
        if seen_nodes.contains(neighbour) {
            continue;
        }
        let Some(neighbour_adjacency_list) = adjacency_map.get(neighbour) else {
            println!("something has gone very wrong");
            continue;
        };
        if neighbour_adjacency_list.contains(&grid[0][2]) {
            node_queue.push_back((*neighbour, (1usize, 2usize), 'r'));
        } else {
            node_queue.push_back((*neighbour, (2usize, 1usize), 'd'));
        }
    }

    while !node_queue.is_empty() {
        let Some((node_id, cur_loc, dir)) = node_queue.pop_front() else {
            println!("Something has gone very wrong");
            continue;
        };
        if seen_nodes.contains(&node_id) {
            continue;
        }
        grid[cur_loc.0][cur_loc.1] = node_id;
        seen_nodes.insert(node_id);

        for neighbour in adjacency_map.get(&node_id).unwrap() {
            if seen_nodes.contains(neighbour) {
                continue;
            }
            
        }
    }
}

fn form_grid(adjacency_map: &HashMap<u16, Vec<u16>>) -> Vec<Vec<u16>> {
    let corners = adjacency_map
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(&k, _)| k)
        .collect::<Vec<u16>>();

    let side_length = adjacency_map.len().sqrt();
    println!("the side_length is {}", side_length);

    let mut grid: Vec<Vec<u16>> = vec![vec![0; side_length]; side_length];
    grid[0][0] = corners[0];

    let (mut seen_nodes, col_lookup, row_lookup) =
        insert_edges(&adjacency_map, corners[0], &mut grid, side_length as u16);

    println!("{:?}", grid);

    grid
}

pub struct Solution {
    connections: HashMap<u16, Vec<u16>>,
    grid: Vec<Vec<u16>>,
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

        form_grid(&connections);

        Self {
            connections,
            grid: Vec::new(),
        }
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
        queue.push_back((1, 1, 0, 0));
        queue.push_back((2, 1, 0, 0));

        while !queue.is_empty() {
            let Some((cur_id, from_id, dx, dy)) = queue.pop_front() else {
                println!("some error has happened");
                continue;
            };
        }

        Err(())
    }
}

use std::collections::{HashMap, HashSet, VecDeque};
use std::{println, vec};
use std::fmt;

use crate::file_reader::FileLineIterator;
use crate::library::Coord2d;
use crate::solver_traits::DaySolution;
#[derive(Debug)]
pub enum Day06Error{
    NotFound
}

impl fmt::Display for Day06Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Day06Error::NotFound => write!(f, "Middle not found"),
        }
    }
}

impl std::error::Error for Day06Error {}


#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Dir {
    Right,
    Down,
}

fn insert_edges(
    adjacency_map: &HashMap<u16, Vec<u16>>,
    corner: u16,
    grid: &mut [Vec<u16>],
    side_length: usize,
) -> HashSet<u16> {
    let mut edge_queue = VecDeque::new();
    let mut seen_edge = HashSet::new();

    if side_length == 0 {
        return seen_edge;
    }

    seen_edge.insert(corner);
    grid[0][0] = corner;

    if let Some(neighbours) = adjacency_map.get(&corner) {
        let initial_moves = [((0, 1), Dir::Right), ((1, 0), Dir::Down)];
        for (&neighbour, (loc, dir)) in neighbours.iter().zip(initial_moves) {
            edge_queue.push_back((neighbour, loc, dir));
        }
    }

    let last_idx = side_length.saturating_sub(1);

    while let Some((edge_id, (row, col), dir)) = edge_queue.pop_front() {
        if row > last_idx || col > last_idx || grid[row][col] != 0 || !seen_edge.insert(edge_id) {
            continue;
        }

        grid[row][col] = edge_id;

        let Some(neighbours) = adjacency_map.get(&edge_id) else {
            continue;
        };

        for &neighbour in neighbours {
            let is_interior = adjacency_map
                .get(&neighbour)
                .is_some_and(|adj| adj.len() == 4);

            if is_interior || seen_edge.contains(&neighbour) {
                continue;
            }

            let next = match dir {
                Dir::Right if col == last_idx => ((1, col), Dir::Down),
                Dir::Right => ((row, col + 1), Dir::Right),
                Dir::Down if row == last_idx => ((row, 1), Dir::Right),
                Dir::Down => ((row + 1, col), Dir::Down),
            };

            edge_queue.push_back((neighbour, next.0, next.1));
        }
    }

    seen_edge
}

fn fill_inner_rings(
    adjacency_map: &HashMap<u16, Vec<u16>>,
    grid: &mut [Vec<u16>],
    side_length: usize,
    seen: &mut HashSet<u16>,
) {
    if side_length < 3 {
        return;
    }

    let max_offset = side_length / 2;

    for offset in 1..=max_offset {
        let min_idx = offset;
        let max_idx = side_length - 1 - offset;

        if min_idx > max_idx {
            break;
        }

        let outer_seen = seen.clone();

        let top_parent = grid[min_idx - 1][min_idx];
        let left_parent = grid[min_idx][min_idx - 1];

        let Some(&corner) = adjacency_map[&top_parent]
            .iter()
            .find(|&id| !seen.contains(id) && adjacency_map[&left_parent].contains(id))
        else {
            break;
        };

        grid[min_idx][min_idx] = corner;
        seen.insert(corner);

        if min_idx == max_idx {
            break;
        }

        let mut queue: VecDeque<(u16, (usize, usize), Dir)> = VecDeque::new();
        let right_anchor = grid[min_idx - 1][min_idx + 1];

        for &neighbour in &adjacency_map[&corner] {
            if seen.contains(&neighbour) {
                continue;
            }
            if adjacency_map[&neighbour].contains(&right_anchor) {
                queue.push_back((neighbour, (min_idx, min_idx + 1), Dir::Right));
            } else {
                queue.push_back((neighbour, (min_idx + 1, min_idx), Dir::Down));
            }
        }

        while let Some((node_id, (row, col), dir)) = queue.pop_front() {
            if row < min_idx || row > max_idx || col < min_idx || col > max_idx {
                continue;
            }
            if grid[row][col] != 0 || !seen.insert(node_id) {
                continue;
            }

            grid[row][col] = node_id;

            for &neighbour in &adjacency_map[&node_id] {
                if seen.contains(&neighbour) {
                    continue;
                }

                let on_current_ring = adjacency_map[&neighbour]
                    .iter()
                    .any(|n| outer_seen.contains(n));

                if !on_current_ring {
                    continue;
                }

                let next = match dir {
                    Dir::Right if col == max_idx => {
                        let next_row = row + 1;
                        (next_row <= max_idx).then_some(((next_row, col), Dir::Down))
                    }
                    Dir::Right => {
                        let next_col = col + 1;
                        (next_col <= max_idx).then_some(((row, next_col), Dir::Right))
                    }
                    Dir::Down if row == max_idx => {
                        let next_col = col + 1;
                        (next_col <= max_idx).then_some(((row, next_col), Dir::Right))
                    }
                    Dir::Down => {
                        let next_row = row + 1;
                        (next_row <= max_idx).then_some(((next_row, col), Dir::Down))
                    }
                };

                if let Some((next_pos, next_dir)) = next {
                    if grid[next_pos.0][next_pos.1] == 0 {
                        queue.push_back((neighbour, next_pos, next_dir));
                    }
                }
            }
        }
    }
}

fn form_grid(adjacency_map: &HashMap<u16, Vec<u16>>) -> Vec<Vec<u16>> {
    let side_length = adjacency_map.len().isqrt();
    let mut grid = vec![vec![0u16; side_length]; side_length];

    let mut corners: Vec<u16> = adjacency_map
        .iter()
        .filter(|(_, adj)| adj.len() == 2)
        .map(|(&id, _)| id)
        .collect();
    corners.sort_unstable();

    let Some(&first_corner) = corners.first() else {
        return grid;
    };

    let mut seen = insert_edges(adjacency_map, first_corner, &mut grid, side_length);
    fill_inner_rings(adjacency_map, &mut grid, side_length, &mut seen);

    grid
}

pub struct Solution {
    connections: HashMap<u16, Vec<u16>>,
    grid: Vec<Vec<u16>>,
}
impl Solution {
    fn get_logical_coord_to(&self, find_ids: HashSet<u16>) -> HashMap<u16, Coord2d> {
        let mut id_to_logical_coord_map: HashMap<u16, Coord2d> = HashMap::new();
        for (row_idx, col_ids) in self.grid.iter().enumerate() {
            for (col_idx, id) in col_ids.iter().enumerate() {
                if !find_ids.contains(id) {
                    continue;
                }
                id_to_logical_coord_map.insert(*id, Coord2d::new(row_idx as i32, col_idx as i32));
            }
        }
        id_to_logical_coord_map
    }
}

impl DaySolution<u16, Coord2d> for Solution {
    type Error = ();
    type PartError = Day06Error;
    fn new(file: FileLineIterator) -> Result<Self, ()> {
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

        let grid = form_grid(&connections);

        Ok(Self { connections, grid })
    }

    fn part1(&self) -> Result<u16, Day06Error> {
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

        Err(Day06Error::NotFound)
    }

    fn part2(&self) -> Result<Coord2d, Day06Error> {
        let interested_points_logical_coord =
            self.get_logical_coord_to(HashSet::from([1, 2, 3, 2026]));

        let real_p1 = Coord2d::new(47, 30);
        let real_p2 = Coord2d::new(29, 59);
        let real_p3 = Coord2d::new(56, 35);

        let diff12 = interested_points_logical_coord[&1] - interested_points_logical_coord[&2];
        let diff13 = interested_points_logical_coord[&1] - interested_points_logical_coord[&3];
        let diff23 = interested_points_logical_coord[&2] - interested_points_logical_coord[&3];

        let d13_12 = diff13 - diff12;
        let d23_13 = diff23 - diff13;
        let d13_23 = diff13 - diff23;
        let d23_12 = diff23 - diff12;
        let d12_13 = diff12 - diff13;

        let real_diff21 = real_p2 - real_p1;
        let real_diff32 = real_p3 - real_p2;
        let real_diff13 = real_p1 - real_p3;

        let d = diff12.x * d13_23.y + diff13.x * d23_12.y + diff23.x * d12_13.y;

        let c12 = diff12.x * diff13.y - diff13.x * diff12.y;
        let c23 = diff13.x * diff23.y - diff23.x * diff13.y;
        let c31 = diff12.x * diff23.y - diff23.x * diff12.y;

        let num_a11 = real_diff21.x * d13_12.y + real_diff32.x * d23_13.y;
        let num_a12 = real_diff21.x * d12_13.x + real_diff32.x * d13_23.x;
        let num_t1 = real_diff32.x * c12 + real_diff21.x * c23 + real_diff13.x * c31;

        let num_a21 = real_diff21.y * d13_12.y + real_diff32.y * d23_13.y;
        let num_a22 = real_diff21.y * d12_13.x + real_diff32.y * d13_23.x;
        let num_t2 = real_diff32.y * c12 + real_diff21.y * c23 + real_diff13.y * c31;

        let diff = interested_points_logical_coord[&1] - interested_points_logical_coord[&2026];

        Ok(Coord2d::new(
            real_p1.x + (num_a11 * diff.x + num_a12 * diff.y + num_t1) / d,
            real_p1.y + (num_a21 * diff.x + num_a22 * diff.y + num_t2) / d,
        ))
    }
}

use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use crate::file_reader::FileLineIterator;
use crate::utils::DaySolution;

#[derive(PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Debug)]
struct Coord2d {
    pub x: i32,
    pub y: i32,
}
impl Coord2d {
    pub fn new(x: i32, y: i32) -> Self {
        Coord2d { x, y }
    }

    pub fn get_diag_first_coord(&self) -> Coord2d {
        if self.x > self.y {
            return Coord2d::new(self.x - self.y, 0);
        }
        Coord2d::new(0, self.y - self.x)
    }

    pub fn delta_distance(&self, other: &Coord2d) -> Coord2d {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        Coord2d::new(dx, dy)
    }

    pub fn get_orth(&self) -> Coord2d {
        Coord2d::new(self.y, -self.x)
    }

    pub fn add(&self, other: &Coord2d) -> Coord2d {
        Coord2d::new(self.x + other.x, self.y + other.y)
    }
}

/*
    lets say T = trees, n = width/legth of the area
*/

pub struct Solution {
    tree_only_grid: Vec<Vec<Coord2d>>,
    global_seen: HashSet<Coord2d>,
    diag_coords: HashMap<Coord2d, Vec<Coord2d>>,
}
impl Solution {
    fn part2_2(&self, prev_coord: &Coord2d, prev_row: usize) -> u32 {
        let mut num_squares = 0u32;
        for k in prev_row + 1..self.tree_only_grid.len() {
            for l in 0..self.tree_only_grid[k].len() {
                let cur_coord = &self.tree_only_grid[k][l];
                if cur_coord.y <= prev_coord.y {
                    continue;
                }
                let change_orth = prev_coord
                    .delta_distance(&cur_coord)
                    .get_orth();
                if !self.global_seen.contains(&prev_coord.add(&change_orth)) {
                    continue;
                }
                if !self.global_seen.contains(&cur_coord.add(&change_orth)){
                    continue;
                }
                num_squares += 1;
            }
        }

        num_squares
    }
}

impl DaySolution<u32, u32> for Solution {
    fn new(file: FileLineIterator) -> Self {
        let mut global_seen: HashSet<Coord2d> = HashSet::new();
        let mut diag_coords: HashMap<Coord2d, Vec<Coord2d>> = HashMap::new();
        let mut tree_only_grid: Vec<Vec<Coord2d>> = Vec::new();

        for (row, line) in file.lines().iter().enumerate() {
            let mut local_tree_only: Vec<Coord2d> = Vec::new();

            for (col, spot) in line.chars().enumerate() {
                if spot != '#' {
                    continue;
                }
                let cur_coord = Coord2d::new(row as i32, col as i32);
                global_seen.insert(cur_coord.clone());
                diag_coords
                    .entry(cur_coord.get_diag_first_coord())
                    .or_default()
                    .push(cur_coord.clone());
                local_tree_only.push(cur_coord);
            }

            tree_only_grid.push(local_tree_only);
        }

        Self {
            tree_only_grid: tree_only_grid,
            global_seen: global_seen,
            diag_coords: diag_coords,
        }
    }
    fn part1(&self) -> Result<u32, ()> {
        // O(n^2)
        let mut num_squares = 0u32;

        for diag_line_coords in self.diag_coords.values() {
            for i in 0..diag_line_coords.len() {
                for j in i + 1..diag_line_coords.len() {
                    if !self
                        .global_seen
                        .contains(&Coord2d::new(diag_line_coords[i].x, diag_line_coords[j].y))
                    {
                        continue;
                    }
                    if !self
                        .global_seen
                        .contains(&Coord2d::new(diag_line_coords[j].x, diag_line_coords[i].y))
                    {
                        continue;
                    }
                    num_squares += 1;
                }
            }
        }

        Ok(num_squares)
    }

    fn part2(&self) -> Result<u32, ()> {
        let mut num_squares = self.part1().unwrap();
        for i in 0..self.tree_only_grid.len() {
            for j in 0..self.tree_only_grid[i].len() {
                num_squares += self.part2_2(&self.tree_only_grid[i][j], i);
            }
        }

        Ok(num_squares)
    }
}

// use nalgebra::{DMatrix, SymmetricEigen};
// use num::{PrimInt, Unsigned};
use std::{
    hash::Hash, ops::{Add, Div, Mul, Range, Sub},
};

/*
if ID is random numbers, then the computer will explode, the responsibility is with the user
*/
// trait ID: Unsigned + PrimInt + Hash + Eq {}
// impl<T: Unsigned + PrimInt + Hash + Eq> ID for T {}

// fn laplacian_from_adjacency_map<T: ID>(
//     num_nodes: usize,
//     adjacency_map: HashMap<T, Vec<T>>,
//     id_to_location: &HashMap<T, usize>,
// ) -> Result<DMatrix<f64>, &'static str> {
//     let mut laplacian: Vec<Vec<i32>> = vec![vec![0; num_nodes]; num_nodes];

//     for (node, neighbours) in &adjacency_map {
//         let Some(cur_node_location) = id_to_location.get(node) else {
//             return Err("The `adjacency_map` and `id_to_location` are not synchronized");
//         };
//         laplacian[*cur_node_location][*cur_node_location] = neighbours.len() as i32;
//         for neighbour in neighbours {
//             let Some(neighbour_location) = id_to_location.get(neighbour) else {
//                 return Err("The `adjacency_map` and `id_to_location` are not synchronized");
//             };
//             laplacian[*cur_node_location][*neighbour_location] -= 1;
//         }
//     }

//     Ok(DMatrix::from_fn(num_nodes, num_nodes, |r, c| {
//         laplacian[r][c] as f64
//     }))
// }

// fn laplacian_of_template_square_grid(side_length: usize) -> Option<DMatrix<f64>> {
//     let num_nodes = side_length * side_length;

//     let mut laplacian: Vec<Vec<i32>> = vec![vec![0; num_nodes]; num_nodes];

//     for col_idx in 0..side_length {
//         for row_idx in col_idx..side_length {
//             if col_idx == row_idx {
//                 let mut min_adj = 2i32;
//                 if col_idx != 0 || col_idx != side_length - 1 {
//                     min_adj += 1;
//                 }
//                 if row_idx != 0 || row_idx != side_length - 1 {
//                     min_adj += 1;
//                 }
//                 laplacian[col_idx][row_idx] = min_adj;
//             }

//         }
//     }

//     Some(DMatrix::from_fn(num_nodes, num_nodes, |r, c| {
//         laplacian[r][c] as f64
//     }))
// }

// fn get_second_third_eigen_vector<T: ID>(
//     num_nodes: usize,
//     adjacency_map: HashMap<T, Vec<T>>,
//     id_to_location: &HashMap<T, usize>,
// ) -> Result<(Vec<f64>, Vec<f64>), &'static str> {
//     let laplacian = match laplacian_from_adjacency_map(num_nodes, adjacency_map, &id_to_location) {
//         Ok(val) => val,
//         Err(msg) => {
//             println!("{}", msg);
//             return Err(msg);
//         }
//     };

//     let eigen = SymmetricEigen::new(laplacian);
//     let mut indices: Vec<usize> = (0..num_nodes).collect();
//     indices.sort_by(|&a, &b| eigen.eigenvalues[a].total_cmp(&eigen.eigenvalues[b]));

//     let v2: Vec<f64> = eigen
//         .eigenvectors
//         .column(indices[1])
//         .iter()
//         .copied()
//         .collect();
//     let v3: Vec<f64> = eigen
//         .eigenvectors
//         .column(indices[2])
//         .iter()
//         .copied()
//         .collect();

//     Ok((v2, v3))
// }

#[derive(PartialEq, Eq, PartialOrd, Ord, Hash, Copy, Clone, Debug)]
pub struct Coord2d {
    pub x: i32,
    pub y: i32,
}
impl Add for Coord2d {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}
impl Sub for Coord2d {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y
        }
    }
}
impl Div<i32> for Coord2d {
    type Output = Self;

    fn div(self, rhs: i32) -> Self::Output {
        Self {
            x: self.x/rhs,
            y: self.y/rhs
        }
    }
}
impl Mul<i32> for Coord2d {
    type Output = Self;
    fn mul(self, rhs: i32) -> Self::Output {
        Self {
            x: self.x*rhs,
            y: self.y*rhs
        }
    }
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

    pub fn get_orth(&self) -> Coord2d {
        Coord2d::new(self.y, -self.x)
    }

    pub fn add(&self, other: &Coord2d) -> Coord2d {
        Coord2d::new(self.x + other.x, self.y + other.y)
    }
    pub fn from_string(coord_string: &String) -> Self {
        let mut splitted_string = coord_string.split(",");
        let x = splitted_string.next().unwrap().parse().unwrap();
        let y = splitted_string.next().unwrap().parse().unwrap();
        Coord2d::new(x, y)
    }

    pub fn calc_area(&self, other: &Coord2d) -> u64 {
        let x_dist_mult = (self.x as i64 - other.x as i64).abs() as u64 + 1u64;
        let y_dist_mult = (self.y as i64 - other.y as i64).abs() as u64 + 1u64;
        x_dist_mult * y_dist_mult
    }
}

#[derive(Clone, Copy)]
pub enum Dir {
    INCREASING,
    DECREASING,
}

#[derive(Debug, Clone, Copy)]
pub enum DirectedEdge<'a> {
    Horizontal {
        start_coord: &'a Coord2d,
        end_coord: &'a Coord2d,
    },
    Vertical {
        start_coord: &'a Coord2d,
        end_coord: &'a Coord2d,
    },
}

impl<'a> DirectedEdge<'a> {
    pub fn new(a: &'a Coord2d, b: &'a Coord2d) -> Result<Self, &'static str> {
        if a.x == b.x {
            if a.y < b.y {
                Ok(DirectedEdge::Vertical {
                    start_coord: a,
                    end_coord: b,
                })
            } else {
                Ok(DirectedEdge::Vertical {
                    start_coord: b,
                    end_coord: a,
                })
            }
        } else if a.y == b.y {
            if a.x < b.x {
                Ok(DirectedEdge::Horizontal {
                    start_coord: a,
                    end_coord: b,
                })
            } else {
                Ok(DirectedEdge::Horizontal {
                    start_coord: b,
                    end_coord: a,
                })
            }
        } else {
            Err("only axis-aligned edges are supported")
        }
    }

    fn get_range(start: u32, end: u32, invalid_dir: Dir) -> Range<u32> {
        match invalid_dir {
            Dir::INCREASING => start..end,
            Dir::DECREASING => (start + 1)..(end + 1),
        }
    }

    pub fn intersects(&self, other: &DirectedEdge, invalid_direction: Dir) -> bool {
        let (h0, h1, v0, v1) = match (self, other) {
            (
                DirectedEdge::Horizontal {
                    start_coord: h0,
                    end_coord: h1,
                },
                DirectedEdge::Vertical {
                    start_coord: v0,
                    end_coord: v1,
                },
            ) => {
                if h0.x == v0.x || h0.x == v1.x {
                    return false;
                }
                if h1.x == v0.x || h1.x == v1.x {
                    return false;
                }
                (h0, h1, v0, v1)
            }
            (
                DirectedEdge::Vertical {
                    start_coord: v0,
                    end_coord: v1,
                },
                DirectedEdge::Horizontal {
                    start_coord: h0,
                    end_coord: h1,
                },
            ) => {
                if v0.y == h0.y || v0.y == h1.y {
                    return false;
                }
                if v1.y == h0.y || v1.y == h1.y {
                    return false;
                }
                (h0, h1, v0, v1)
            }
            _ => return false,
        };

        let y = h0.y;
        let x0 = h0.x;
        let x1 = h1.x;

        let x = v0.x;
        let y0 = v0.y;
        let y1 = v1.y;
        let x_range = DirectedEdge::get_range(x0 as u32, x1 as u32, invalid_direction);
        let y_range = DirectedEdge::get_range(y0 as u32, y1 as u32, invalid_direction);

        x_range.contains(&(x as u32)) && y_range.contains(&(y as u32))
    }

    pub fn intersects_with_any_edges(
        &self,
        others: &Vec<DirectedEdge<'a>>,
        invalid_direction: Dir,
    ) -> bool {
        others
            .iter()
            .any(|other| self.intersects(other, invalid_direction))
    }
}

// struct UndirectedEdgeWithoutCoord<ID> {
//     point1: ID,
//     point2: ID,
//     // maybe weight can be added later
// }
// impl<ID> UndirectedEdgeWithoutCoord<ID> {
//     fn new(point1: ID, point2: ID) -> UndirectedEdgeWithoutCoord<ID> {
//         Self { point1, point2 }
//     }
// }

// struct SquareGrid<T: ID> {
//     graph: Vec<Vec<T>>,
//     id_to_coord: HashMap<T, Coord2d>,
//     id_to_location: HashMap<T, usize>,
// }
// impl<T: ID> SquareGrid<T> {
//     fn from_undirected_edge(
//         edge_list: &Vec<UndirectedEdgeWithoutCoord<T>>,
//     ) -> Result<SquareGrid<T>, &'static str> {
//         let mut adjacency_map: HashMap<T, Vec<T>> = HashMap::new();
//         let mut nodes: HashSet<T> = HashSet::new();
//         for edge in edge_list {
//             nodes.insert(edge.point1);
//             nodes.insert(edge.point2);

//             adjacency_map
//                 .entry(edge.point1)
//                 .or_default()
//                 .push(edge.point2);

//             adjacency_map
//                 .entry(edge.point2)
//                 .or_default()
//                 .push(edge.point1);
//         }

//         let id_to_location = nodes
//             .iter()
//             .enumerate()
//             .map(|(location, &node_id)| (node_id, location))
//             .collect::<HashMap<T, usize>>();

//         let num_nodes = adjacency_map.len();

//         let (v2, v3) =
//             match get_second_third_eigen_vector(num_nodes, adjacency_map, &id_to_location) {
//                 Ok((val2, val3)) => (val2, val3),
//                 Err(msg) => {
//                     println!("{}", msg);
//                     return Err(msg);
//                 }
//             };

//         Ok(Self {
//             graph: Vec::new(),
//             id_to_coord: HashMap::new(),
//             id_to_location,
//         })
//     }
// }

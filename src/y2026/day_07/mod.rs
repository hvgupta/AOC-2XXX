use std::collections::HashMap;

use crate::file_reader::FileLineIterator;
use crate::library::{Coord2d, RREF};
use crate::solver_traits::DaySolution;

fn parse_coord_out(coord_string: String) -> Result<Coord2d, String> {
    let Some((lhs, rhs)) = coord_string.split_once(",") else {
        let error_msg = String::from("coordinate not found for `at`");
        println!("{}", error_msg);
        return Err(error_msg);
    };
    let Ok(parsed_lhs) = lhs.parse::<i32>() else {
        let error_msg = String::from("lhs is not parsable");
        println!("{}", error_msg);
        return Err(error_msg);
    };

    let Ok(parsed_rhs) = rhs.parse::<i32>() else {
        let error_msg = String::from("rhs is not parsable");
        println!("{}", error_msg);
        return Err(error_msg);
    };

    Ok(Coord2d::new(parsed_lhs, parsed_rhs))
}

#[derive(Debug, Clone)]
enum At {
    Point { loc: Coord2d },
    AwayFrom { delta: Coord2d, from: String },
    Between { name1: String, name2: String },
}
#[derive(Debug, Clone)]
struct Location {
    name: String,
    at: At,
}
impl Location {
    fn new(input_str: String) -> Result<Location, String> {
        let splitted_str = input_str.split(" ").collect::<Vec<&str>>();
        let name = splitted_str[0].to_owned();
        match splitted_str[2] {
            "at" => {
                let loc_coord = match parse_coord_out(splitted_str[3].to_owned()) {
                    Ok(_loc_coord) => _loc_coord,
                    Err(error_msg) => return Err(error_msg),
                };

                Ok(Self {
                    name: name,
                    at: At::Point { loc: loc_coord },
                })
            }
            "between" => Ok(Self {
                name,
                at: At::Between {
                    name1: splitted_str[3].to_owned(),
                    name2: splitted_str[5].to_owned(),
                },
            }),
            _ => {
                let loc_coord = match parse_coord_out(splitted_str[2].to_owned()) {
                    Ok(_loc_coord) => _loc_coord,
                    Err(error_msg) => return Err(error_msg),
                };
                Ok(Self {
                    name,
                    at: At::AwayFrom {
                        delta: loc_coord,
                        from: splitted_str[4].to_owned(),
                    },
                })
            }
        }
    }

    fn get_at(&self) -> &At {
        &self.at
    }

    fn get_name(&self) -> &String {
        &self.name
    }
}

struct LocSolutions {
    location_to_pos: HashMap<String, usize>,
    sol_x: Option<HashMap<usize, f64>>,
    sol_y: Option<HashMap<usize, f64>>,
}

pub struct Solution {
    relray: Vec<Location>,
}
impl Solution {
    fn build_location_map(&self) -> HashMap<String, usize> {
        let mut location_to_pos = HashMap::new();
        let mut next_idx = 0usize;

        let mut register = |name: &str| {
            if !location_to_pos.contains_key(name) {
                location_to_pos.insert(name.to_owned(), next_idx);
                next_idx += 1;
            }
        };

        for loc in &self.relray {
            register(&loc.name);
            match &loc.at {
                At::Point { .. } => {}
                At::AwayFrom { from, .. } => register(from),
                At::Between { name1, name2 } => {
                    register(name1);
                    register(name2);
                }
            }
        }

        location_to_pos
    }
    fn sol_for_locs(&self) -> LocSolutions {
        let location_to_pos: HashMap<String, usize> = self.build_location_map();
        let num_locs = location_to_pos.len();

        let mut matrix_x: Vec<Vec<i32>> = Vec::new();
        let mut matrix_y: Vec<Vec<i32>> = Vec::new();

        for location in &self.relray {
            let mut local_x: Vec<i32> = vec![0; num_locs + 1];
            let mut local_y: Vec<i32> = vec![0; num_locs + 1];
            let Some(&name_idx) = location_to_pos.get(location.get_name()) else {
                continue;
            };
            match location.get_at() {
                At::Point { loc } => {
                    local_x[name_idx] = 1;
                    local_x[num_locs] = loc.x;

                    local_y[name_idx] = 1;
                    local_y[num_locs] = loc.y;
                }
                At::AwayFrom { delta, from } => {
                    let Some(&from_idx) = location_to_pos.get(from) else {
                        continue;
                    };
                    local_x[name_idx] = -1;
                    local_x[from_idx] = 1;
                    local_x[num_locs] = -delta.x;

                    local_y[name_idx] = -1;
                    local_y[from_idx] = 1;
                    local_y[num_locs] = -delta.y;
                }
                At::Between { name1, name2 } => {
                    let Some(&name1_idx) = location_to_pos.get(name1) else {
                        continue;
                    };
                    let Some(&name2_idx) = location_to_pos.get(name2) else {
                        continue;
                    };

                    local_x[name1_idx] = 1;
                    local_x[name2_idx] = 1;
                    local_x[name_idx] = -2;

                    local_y[name1_idx] = 1;
                    local_y[name2_idx] = 1;
                    local_y[name_idx] = -2;
                }
            }
            matrix_x.push(local_x);
            matrix_y.push(local_y);
        }
        let mut rref_x = match RREF::new(matrix_x) {
            Ok(_rref) => _rref,
            Err(err) => {
                println!("rref of x has error {:?}", err);
                return LocSolutions {
                    location_to_pos,
                    sol_x: None,
                    sol_y: None,
                };
            }
        };
        let mut rref_y = match RREF::new(matrix_y) {
            Ok(_rref) => _rref,
            Err(err) => {
                println!("rref of y has error {:?}", err);
                return LocSolutions {
                    location_to_pos,
                    sol_x: None,
                    sol_y: None,
                };
            }
        };

        LocSolutions {
            location_to_pos,
            sol_x: rref_x.run(),
            sol_y: rref_y.run(),
        }
    }
}
impl DaySolution<Coord2d, Coord2d> for Solution {
    type Error = ();
    fn new(file: FileLineIterator) -> Result<Self, ()> {
        let mut name_to_rel_loc: Vec<Location> = Vec::new();

        for line in file.lines() {
            let location = match Location::new(line.to_owned()) {
                Ok(_loc) => _loc,
                Err(_) => continue,
            };

            name_to_rel_loc.push(location);
        }

        Ok(Self {
            relray: name_to_rel_loc,
        })
    }

    fn part1(&self) -> Result<Coord2d, ()> {
        let locsol = self.sol_for_locs();
        let (out_x, out_y) = match (locsol.sol_x, locsol.sol_y) {
            (Some(_x), Some(_y)) => (_x, _y),
            (Some(_), None) => {
                println!("the simplification didnt run properly for y");
                return Err(());
            }
            (None, Some(_)) => {
                println!("the simplification didnt run properly for x");
                return Err(());
            }
            _ => {
                return Err(());
            }
        };

        let Some(shovel_idx) = locsol.location_to_pos.get("SHOVEL") else {
            return Err(());
        };

        Ok(Coord2d::new(
            out_x.get(shovel_idx).unwrap_or(&-1f64).floor() as i32,
            out_y.get(shovel_idx).unwrap_or(&-1f64).floor() as i32,
        ))
    }

    fn part2(&self) -> Result<Coord2d, ()> {
        let locsol = self.sol_for_locs();
        let (out_x, out_y) = match (locsol.sol_x, locsol.sol_y) {
            (Some(_x), Some(_y)) => (_x, _y),
            (Some(_), None) => {
                println!("the simplification didnt run properly for y");
                return Err(());
            }
            (None, Some(_)) => {
                println!("the simplification didnt run properly for x");
                return Err(());
            }
            _ => {
                return Err(());
            }
        };

        let Some(shovel_idx) = locsol.location_to_pos.get("X") else {
            return Err(());
        };

        Ok(Coord2d::new(
            out_x.get(shovel_idx).unwrap_or(&-1f64).floor() as i32,
            out_y.get(shovel_idx).unwrap_or(&-1f64).floor() as i32,
        ))
    }
}

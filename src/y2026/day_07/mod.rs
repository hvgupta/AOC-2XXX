use std::collections::{HashMap, VecDeque};

use crate::file_reader::FileLineIterator;
use crate::library::Coord2d;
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

pub struct Solution {
    name_to_rel_loc: Vec<Location>,
}
impl DaySolution<Coord2d, u64> for Solution {
    fn new(file: FileLineIterator) -> Self {
        let mut name_to_rel_loc: Vec<Location> = Vec::new();

        for line in file.lines() {
            let location = match Location::new(line.to_owned()) {
                Ok(_loc) => _loc,
                Err(_) => continue,
            };

            name_to_rel_loc.push(location);
        }

        Self { name_to_rel_loc }
    }

    fn part1(&self) -> Result<Coord2d, ()> {
        let mut name_to_coord: HashMap<String, Coord2d> = HashMap::new();
        let mut later_queue: VecDeque<Location> = VecDeque::from(self.name_to_rel_loc.clone());
        let mut cur_num = 0;
        while let Some(rel_loc) = later_queue.pop_front() && cur_num < 8000 {
            println!("{:?}\n\t{:?}", rel_loc, name_to_coord);
            cur_num+=1;
            match rel_loc.get_at() {
                At::Point { loc } => {
                    name_to_coord.insert(rel_loc.get_name().to_owned(), loc.clone());
                    println!("\tadded into point :)");
                    continue;
                }
                At::AwayFrom { delta, from } => {
                    if !name_to_coord.contains_key(from)
                        && !name_to_coord.contains_key(rel_loc.get_name())
                    {
                        println!("\tnone of the info is there");
                        later_queue.push_back(rel_loc);
                        continue;
                    }
                    if name_to_coord.contains_key(from)
                        && name_to_coord.contains_key(rel_loc.get_name())
                    {
                        println!("\tall of the info is there");
                        continue;
                    }

                    if name_to_coord.contains_key(from) {
                        let Some(rel_coord) = name_to_coord.get(from) else {
                            println!("something weird has happened in AwayFrom");
                            return Err(());
                        };
                        name_to_coord
                            .insert(rel_loc.get_name().to_owned(), (*rel_coord) + (*delta));
                        println!("\tadded lhs into map");
                    } else {
                        let Some(cur_coord) = name_to_coord.get(rel_loc.get_name()) else {
                            println!("something weird has happened in AwayFrom");
                            return Err(());
                        };
                        name_to_coord.insert(from.to_owned(), (*cur_coord) - (*delta));
                        println!("\tadded rhs into map")
                    }
                }
                At::Between { name1, name2 } => {
                    if name_to_coord.contains_key(name1)
                        && name_to_coord.contains_key(name2)
                        && name_to_coord.contains_key(rel_loc.get_name())
                    {
                        println!("\tall of the info is there");
                        continue;
                    }
                    if !(name_to_coord.contains_key(name1) ^ name_to_coord.contains_key(name2))
                        || !name_to_coord.contains_key(rel_loc.get_name())
                    {
                        println!("\tnone of the info is there");
                        later_queue.push_back(rel_loc);
                        continue;
                    }
                    match (
                        name_to_coord.get(name1),
                        name_to_coord.get(name2),
                        name_to_coord.get(rel_loc.get_name()),
                    ) {
                        (Some(&val1), Some(&val2), None) => {
                            name_to_coord
                                .insert(rel_loc.get_name().to_owned(), (val1 + val2) / 2i32);
                            println!("\tadded the lhs into map");
                        }
                        (Some(&val1), None, Some(&val2)) => {
                            name_to_coord.insert(name2.to_owned(), val2 * 2i32 - val1);
                            println!("\tadded rhs.1 into map");
                        }
                        (None, Some(&val1), Some(&val2)) => {
                            name_to_coord.insert(name1.to_owned(), val2 * 2i32 - val1);
                            println!("\tadded rhs.0 into map");
                        }
                        _ => continue,
                    };
                }
            };
        }

        Ok(name_to_coord["SHOVEL"])
    }

    fn part2(&self) -> Result<u64, ()> {
        Ok(0)
    }
}

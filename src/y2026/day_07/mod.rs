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

enum At {
    Point { loc: Coord2d },
    AwayFrom { delta: Coord2d, from: String },
    Between { name1: String, name2: String },
}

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
}

struct Solution {
    locations: Vec<Location>,
}
impl DaySolution<Coord2d, u64> for Solution {
    fn new(file: FileLineIterator) -> Self {
        Self {
            locations: file
                .lines()
                .iter()
                .map(|line| Location::new(line.clone()).unwrap())
                .collect(),
        }
    }

    fn part1(&self) -> Result<Coord2d, ()> {
        Ok(Coord2d { x: 1, y: 1 })
    }

    fn part2(&self) -> Result<u64, ()> {
        Ok(0)
    }
}

use crate::file_reader::FileLineIterator;
use std::{error::Error, fmt::Debug};

fn part_output<T, U: Debug, E: Debug>(
    function: fn(&T) -> Result<U, E>,
    part: u8,
    part_input: &T,
) -> String {
    match function(part_input) {
        Ok(result) => format!("Part {}: {:?}", part, result),
        Err(msg) => format!("Error in Part {}: {:?}", part, msg),
    }
}

pub trait DaySolution<Part1Output: Debug, Part2Output: Debug>: Sized {
    type Error: std::fmt::Debug;
    type PartError: std::fmt::Debug + Error;

    fn new(file: FileLineIterator) -> Result<Self, Self::Error>;

    fn part1(&self) -> Result<Part1Output, Self::PartError>;
    fn part2(&self) -> Result<Part2Output, Self::PartError>;

    fn run(input_path: &str, part: u8) -> String {
        let Ok(lines) = FileLineIterator::new(input_path) else {
            return format!("Failed to read input at {}", input_path);
        };

        let solution = match Self::new(lines) {
            Ok(_sol) => _sol,
            Err(val) => {
                println!("the error is {:?}", val);
                return "".to_owned();
            }
        };

        match part {
            1 => part_output(Self::part1, part, &solution),
            2 => part_output(Self::part2, part, &solution),
            _ => "Invalid part number".to_string(),
        }
    }
}

#[macro_export]
macro_rules! register_year {
    ($year:literal, { $( $day_str:literal => $mod_name:ident ),* $(,)? }) => {
        $( mod $mod_name; )*

        pub fn run_year(day_number: String, part: u8) -> String {
            use $crate::solver_traits::DaySolution;
            match day_number.as_str() {
                $(
                    $day_str => {
                        let path = format!("src/y{}/{}/input.txt", $year, stringify!($mod_name));
                        $mod_name::Solution::run(&path, part)
                    }
                )*
                _ => "some bug".to_string(),
            }
        }
    };
}

use std::{cmp::Ordering, collections::HashMap, iter::zip};

use num_traits::{AsPrimitive, Zero};

pub enum ConversionResult<T, E> {
    Err(E),
    Zero,
    Ok(T),
}

fn convert_to_f64_matrix<T>(matrix: &Vec<Vec<T>>) -> ConversionResult<Vec<Vec<f64>>, String>
where
    T: AsPrimitive<f64> + Zero + PartialOrd + Copy,
{
    let mut converted_matrix: Vec<Vec<f64>> = Vec::new();
    let num_cols = matrix[0].len();
    let mut all_zero = true;

    for row in matrix {
        if row.len() != num_cols {
            return ConversionResult::Err(
                "The matrix needs to be a regular N x M matrix".to_owned(),
            );
        }
        let mut local_row: Vec<f64> = Vec::new();
        for (idx, &val) in row.iter().enumerate() {
            if val == T::zero() {
                continue;
            }
            all_zero = false;
            local_row.push(val.as_());
        }

        converted_matrix.push(local_row);
    }

    if all_zero {
        return ConversionResult::Zero;
    }

    ConversionResult::Ok(converted_matrix)
}

pub fn RREF<T>(matrix: &Vec<Vec<T>>) -> ConversionResult<HashMap<usize, f64>, String>
where
    T: AsPrimitive<f64> + Zero + PartialOrd + Copy,
{
    let mut converted_matrix = match convert_to_f64_matrix(matrix) {
        ConversionResult::Ok(mat) => mat,
        ConversionResult::Zero => return ConversionResult::Zero,
        ConversionResult::Err(e) => return ConversionResult::Err(e),
    };

    converted_matrix.sort_by(|a, b| {
        for (&i, &j) in zip(a, b) {
            if (i == 0.0 && j == 0.0) || i == j {
                continue;
            }
            if i == 0.0 {
                return Ordering::Greater;
            }
            if j == 0.0 {
                return Ordering::Less;
            }
            return i.total_cmp(&j);
        }

        Ordering::Equal
    });

    ConversionResult::Ok(HashMap::new())
}

use std::{cmp::Ordering, iter::zip, ops::Index};

use num_traits::{AsPrimitive, Zero};

pub enum ConversionResult<T, E> {
    Err(E),
    Zero,
    Ok(T),
}

pub struct RREF {
    matrix: Vec<Vec<f64>>,
}
impl RREF {
    pub fn new<T>(matrix: &Vec<Vec<T>>) -> ConversionResult<Self, String>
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
            for &val in row {
                if val != T::zero() {
                    all_zero = false;
                }
                local_row.push(val.as_());
            }

            converted_matrix.push(local_row);
        }

        if all_zero {
            return ConversionResult::Zero;
        }

        return ConversionResult::Ok(Self {
            matrix: converted_matrix,
        });
    }

    fn to_REF(&mut self) {
        self.matrix.sort_by(|a, b| {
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
        let n = self.matrix.len();
        let m = self.matrix[0].len();
        for row_idx in 0..n {
            let Some(pivot_col) = self.matrix[row_idx].iter().position(|&val| val != 0f64) else {
                continue;
            };
            if pivot_col == m - 1 {
                continue;
            }
            let mult_val = 1f64 / self.matrix.index(row_idx).index(pivot_col);
            for col_idx in 0..m {
                let Some(cell) = self
                    .matrix
                    .get_mut(row_idx)
                    .and_then(|rows| rows.get_mut(col_idx))
                else {
                    continue;
                };
                *cell *= mult_val;
            }

            for next_row_idx in (row_idx + 1)..n {
                let cell_val = self.matrix[next_row_idx][pivot_col];
                if cell_val == 0f64 {
                    continue;
                }
                for col_idx in 0..m {
                    let prev_val = self.matrix[row_idx][col_idx].clone();

                    let Some(cell) = self
                        .matrix
                        .get_mut(next_row_idx)
                        .and_then(|rows| rows.get_mut(col_idx))
                    else {
                        continue;
                    };

                    (*cell) -= prev_val * cell_val;
                }
            }
        }
    }

    pub fn run(&mut self) {
        self.to_REF();
    }
}

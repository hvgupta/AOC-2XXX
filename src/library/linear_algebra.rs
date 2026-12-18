use num_traits::{AsPrimitive, Zero};
use std::collections::HashMap;

const EPS: f64 = 1e-9;

fn check_finite(matrix: &Vec<Vec<f64>>) -> bool {
    matrix.iter().all(|row| row.iter().all(|v| v.is_finite()))
}

#[derive(Debug, PartialEq)]
pub enum MatrixError {
    Empty,
    Jagged,
}
pub struct RREF {
    matrix: Vec<Vec<f64>>,
}
impl RREF {
    pub fn new<T>(matrix: Vec<Vec<T>>) -> Result<Self, MatrixError>
    where
        T: AsPrimitive<f64> + Zero + PartialOrd + Copy,
    {
        let mut converted_matrix: Vec<Vec<f64>> = Vec::new();
        if matrix.is_empty() || matrix[0].len() < 2 {
            return Err(MatrixError::Empty);
        }
        
        let num_cols = matrix[0].len();

        for row in matrix {
            if row.len() != num_cols {
                return Err(MatrixError::Jagged);
            }
            let mut local_row: Vec<f64> = Vec::new();
            for val in row {
                local_row.push(val.as_());
            }

            converted_matrix.push(local_row);
        }

        return Ok(Self {
            matrix: converted_matrix,
        });
    }

    fn to_ref(&mut self) {
        let n = self.matrix.len();
        let m = self.matrix[0].len();

        for row_idx in 0..n {
            let best_row = (row_idx..n)
                .filter_map(|r| {
                    self.matrix[r]
                        .iter()
                        .position(|&val| val.abs() > EPS)
                        .map(|col| (r, col))
                })
                .min_by_key(|&(_, col)| col);

            let Some((target_row, pivot_col)) = best_row else {
                break;
            };

            self.matrix.swap(row_idx, target_row);

            let pivot_val = self.matrix[row_idx][pivot_col];
            for col_idx in pivot_col..m {
                self.matrix[row_idx][col_idx] /= pivot_val;
            }

            for next_row_idx in (row_idx + 1)..n {
                let factor = self.matrix[next_row_idx][pivot_col];
                if factor.abs() < EPS {
                    continue;
                }
                for col_idx in pivot_col..m {
                    self.matrix[next_row_idx][col_idx] -= self.matrix[row_idx][col_idx] * factor;
                }
            }
        }
    }

    fn get_col_to_row(&self) -> (HashMap<usize, usize>, HashMap<usize, usize>) {
        let mut col_to_row: HashMap<usize, usize> = HashMap::new();
        let mut row_to_col: HashMap<usize, usize> = HashMap::new();
        let m = self.matrix[0].len();
        for row_idx in 0..self.matrix.len() {
            let Some(pivot_col) = self.matrix[row_idx].iter().position(|&val| val.abs() > EPS)
            else {
                continue;
            };
            if pivot_col == m - 1 {
                continue;
            }

            col_to_row.insert(pivot_col, row_idx);
            row_to_col.insert(row_idx, pivot_col);
        }

        (col_to_row, row_to_col)
    }

    fn row_op(
        &mut self,
        mult_val: f64,
        row_idx: usize,
        col_idx: usize,
        row_of_cur_non_pivot: usize,
    ) {
        let m = self.matrix[0].len();
        for other_col_idx in col_idx..m {
            let cur_val = self.matrix[row_of_cur_non_pivot][other_col_idx].clone();
            let Some(cell) = self
                .matrix
                .get_mut(row_idx)
                .and_then(|row| row.get_mut(other_col_idx))
            else {
                continue;
            };

            (*cell) -= cur_val * mult_val;
        }
    }

    pub fn run(&mut self) -> Option<HashMap<usize, f64>> {
        if !check_finite(&self.matrix) {
            return None;
        }
        self.to_ref();

        let (col_to_row, row_to_col) = self.get_col_to_row();
        let n = self.matrix.len();
        let m = self.matrix[0].len();

        for row_idx in 0..n {
            if !row_to_col.contains_key(&row_idx) && self.matrix[row_idx][m - 1].abs() > EPS {
                return None;
            }
        }

        for row_idx in (0..n).rev() {
            let Some(&pivot_col_idx) = row_to_col.get(&row_idx) else {
                continue;
            };
            for col_idx in pivot_col_idx + 1..m - 1 {
                let mult_val = self.matrix[row_idx][col_idx];
                if mult_val.abs() < EPS {
                    continue;
                }
                let Some(&row_of_cur_non_pivot) = col_to_row.get(&col_idx) else {
                    continue;
                };
                self.row_op(mult_val, row_idx, col_idx, row_of_cur_non_pivot);
            }
        }

        let mut rref_result: HashMap<usize, f64> = HashMap::new();
        for (&row_idx, &pivot_col_idx) in &row_to_col {
            rref_result.insert(pivot_col_idx, self.matrix[row_idx][m - 1]);
        }

        Some(rref_result)
    }
}

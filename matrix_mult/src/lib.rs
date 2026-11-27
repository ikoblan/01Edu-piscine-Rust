use std::ops::Mul;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Matrix<T>(pub Vec<Vec<T>>);

impl<T> Matrix<T> {
    pub fn number_of_cols(&self) -> usize {
        self.0.first().map_or(0, |row| row.len())
    }

    pub fn number_of_rows(&self) -> usize {
        self.0.len()
    }

    pub fn row(&self, n: usize) -> Vec<T>
    where
        T: Clone,
    {
        self.0[n].clone()
    }

    pub fn col(&self, n: usize) -> Vec<T>
    where
        T: Clone,
    {
        self.0.iter().map(|row| row[n].clone()).collect()
    }
}

impl<T> Mul for Matrix<T>
where
    T: Clone + Default + std::ops::Mul<Output = T> + std::ops::Add<Output = T>,
{
    type Output = Option<Matrix<T>>;

    fn mul(self, rhs: Self) -> Self::Output {
        // Для A × B: количество столбцов A
        // должно совпадать с количеством строк B.
        if self.number_of_cols() != rhs.number_of_rows() {
            return None;
        }

        let rows = self.number_of_rows();
        let cols = rhs.number_of_cols();

        let mut result = Vec::with_capacity(rows);

        for i in 0..rows {
            let mut result_row = Vec::with_capacity(cols);

            for j in 0..cols {
                let mut sum = T::default();

                for k in 0..self.number_of_cols() {
                    sum = sum + self.0[i][k].clone() * rhs.0[k][j].clone();
                }

                result_row.push(sum);
            }

            result.push(result_row);
        }

        Some(Matrix(result))
    }
}

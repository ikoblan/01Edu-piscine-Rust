// Definition of the Scalar trait (as expected from the lalgebra-scalar exercise)
pub trait Scalar: Copy {
    fn zero() -> Self;
    fn one() -> Self;
}

// Implement Scalar for standard numeric types used in tests
impl Scalar for u32 {
    fn zero() -> Self { 0 }
    fn one() -> Self { 1 }
}

impl Scalar for i32 {
    fn zero() -> Self { 0 }
    fn one() -> Self { 1 }
}

impl Scalar for f64 {
    fn zero() -> Self { 0.0 }
    fn one() -> Self { 1.0 }
}

#[derive(Debug, Eq, PartialEq, Clone, Copy)]
pub struct Matrix<const W: usize, const H: usize, T>(pub [[T; W]; H]);

impl<const W: usize, const H: usize, T: Scalar> Matrix<W, H, T> {
    /// Returns a matrix of size W x H filled with T::zero()
    pub fn zero() -> Self {
        Matrix([[T::zero(); W]; H])
    }
}

impl<const S: usize, T: Scalar> Matrix<S, S, T> {
    /// Returns the identity matrix of size S x S
    pub fn identity() -> Self {
        let mut data = [[T::zero(); S]; S];
        for i in 0..S {
            data[i][i] = T::one();
        }
        Matrix(data)
    }
}
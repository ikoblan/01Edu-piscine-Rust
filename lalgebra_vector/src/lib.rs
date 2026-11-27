use std::ops::{Add, Mul};

pub trait Scalar: Copy + Add<Output = Self> + Mul<Output = Self> + Default {}

impl<T> Scalar for T where T: Copy + Add<Output = T> + Mul<Output = T> + Default {}

#[derive(Debug, PartialEq, Clone)]
pub struct Vector<T: Scalar>(pub Vec<T>);

impl<T: Scalar> Add for Vector<T> {
    type Output = Option<Self>;

    fn add(self, rhs: Self) -> Self::Output {
        if self.0.len() != rhs.0.len() {
            return None;
        }

        let result = self
            .0
            .into_iter()
            .zip(rhs.0)
            .map(|(a, b)| a + b)
            .collect();

        Some(Vector(result))
    }
}

impl<T: Scalar> Vector<T> {
    pub fn dot(self, rhs: Self) -> Option<T> {
        if self.0.len() != rhs.0.len() {
            return None;
        }

        let result = self
            .0
            .into_iter()
            .zip(rhs.0)
            .map(|(a, b)| a * b)
            .fold(T::default(), |acc, x| acc + x);

        Some(result)
    }
}

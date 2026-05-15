mod iterators;
mod pattern_matching;
mod temporals;

use std::fmt::Debug;
use std::ops::{Add, Mul};

/// memory optimized dense matrix structrue for scientific computing
#[derive(Debug, Clone)]
pub struct DenseMatrix<T> {
    rows: usize,
    cols: usize,
    data: Vec<T>,
}

impl<T> DenseMatrix<T> where T: Copy + Default + Add<Output=T> + Mul<Output=T> + Debug, {
    /// Constructs a new dense matrix with specified dimensions and default values
    pub fn new(rows: usize, cols: usize) -> Self {
        DenseMatrix {
            rows,
            cols,
            data: vec![T::default(); rows * cols],
        }
    }

    /// Constructs a new dense matrix from a vector
    pub fn from_vec(rows: usize, cols: usize, data: Vec<T>) -> Self {
        DenseMatrix {
            rows,
            cols,
            data,
        }
    }

    /// Returns the element at the specified row and column
    pub fn get(&self, row: usize, col: usize) -> T {
        self.data[row * self.cols + col]
    }

    /// Sets the element at the specified row and column
    pub fn set(&mut self, row: usize, col: usize, value: T) {
        self.data[row * self.cols + col] = value;
    }

    /// Returns an iterator over the elements of a given row.
    /// The iterator is inlined at compile-time
    /// ensuring no additional runtime overhead over a manual slice
    pub fn row_iter(&self, row: usize) -> impl Iterator<Item=&T> {
        let start = row * self.cols;
        let end = start + self.cols;
        self.data[start..end].iter()
    }

    /// Perform matrix multiplication between two dense matrices
    /// Implements the mathematical formula:
    /// C[i,j] = \sum_{k=0}^{n-1} (A[i,k] * B[k,j])
    /// The use of iterator combinators (map and fold) achieves
    /// the same efficiency as hand-optimized loop
    ///
    pub fn mul(&self, other: &DenseMatrix<T>) -> DenseMatrix<T> {
        assert_eq!(self.cols, other.rows, "Matrix dimensions do not match");
        let mut result = DenseMatrix::new(self.rows, other.cols);
        for i in 0..self.rows {
            for j in 0..other.cols {
                let sum = (0..self.cols).map(|k| self.get(i, k) * other.get(k, j)).fold(T::default(), |acc, x| acc + x);
                result.set(i,j, sum)
            }
        }
        result
    }

    /// Demonstrates mem safety and liftime enforcement in Rust.
    /// The Function takes a slice of data and computes the sum of its first and second halves
    /// The borrow checker ensures that no dangling references occurs, upholding the invariant
    /// Validity \implies Memory Safety
    pub fn compute_sums<'a>(data: &'a [i32]) -> (i32, i32) {
        let mid = data.len() / 2;
        let sum_first: i32 = data[..mid].iter().sum();
        let sum_second: i32 = data[mid..].iter().sum();
        (sum_first, sum_second)
    }


}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1() {
        let a = DenseMatrix::from_vec(2, 3, vec![1, 2, 3, 4, 5, 6]);
        let b = DenseMatrix::from_vec(3, 2, vec![7, 8, 9, 10, 11, 12]);
        let c = a.mul(&b);
        println!("Matrix A: {:?}", a);
        println!("Matrix B: {:?}", b);
        println!("Matrix C: {:?}", c);
        assert_eq!(c.rows, 2);
        assert_eq!(c.cols, 2);
        assert_eq!(c.data, vec![58, 64, 139, 154]);

        for (i, row) in c.data.chunks(c.cols).enumerate() {
            println!("Row {}: {:?}", i, row);
        }

        let data = vec![10, 20, 30, 40, 50, 60];
        let (sum_first, sum_second) = DenseMatrix::<i32>::compute_sums(&data);
        println!("Sum of first half: {}, Sum of second half: {}", sum_first, sum_second);
        assert_eq!(sum_first, 60);
        assert_eq!(sum_second, 150);

    }

}
// 73. Set Matrix Zeroes — Medium
// https://leetcode.com/problems/set-matrix-zeroes/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn set_zeroes(matrix: &mut [Vec<i32>]) {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interior_zero() {
        let mut m = vec![vec![1, 2, 3], vec![4, 0, 6], vec![7, 8, 9]];
        Solution::set_zeroes(&mut m);
        assert_eq!(vec![vec![1, 0, 3], vec![0, 0, 0], vec![7, 0, 9]], m);
    }

    #[test]
    fn first_row_and_column() {
        let mut m = vec![vec![0, 2], vec![3, 4]];
        Solution::set_zeroes(&mut m);
        assert_eq!(vec![vec![0, 0], vec![0, 4]], m);
    }

    #[test]
    fn no_zeros() {
        let mut m = vec![vec![1, 2]];
        Solution::set_zeroes(&mut m);
        assert_eq!(vec![vec![1, 2]], m);
    }
}

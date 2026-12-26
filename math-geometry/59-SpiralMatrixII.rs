// 59. Spiral Matrix II — Medium
// https://leetcode.com/problems/spiral-matrix-ii/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn generate_matrix(n: i32) -> Vec<Vec<i32>> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn three_by_three() {
        assert_eq!(
            vec![vec![1, 2, 3], vec![8, 9, 4], vec![7, 6, 5]],
            Solution::generate_matrix(3)
        );
    }

    #[test]
    fn single_cell() {
        assert_eq!(vec![vec![1]], Solution::generate_matrix(1));
    }

    #[test]
    fn two_by_two() {
        assert_eq!(vec![vec![1, 2], vec![4, 3]], Solution::generate_matrix(2));
    }
}

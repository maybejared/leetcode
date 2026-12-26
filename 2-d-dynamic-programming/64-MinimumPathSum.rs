// 64. Minimum Path Sum — Medium
// https://leetcode.com/problems/minimum-path-sum/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn min_path_sum(grid: Vec<Vec<i32>>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn square_grid() {
        assert_eq!(
            7,
            Solution::min_path_sum(vec![vec![1, 3, 1], vec![1, 5, 1], vec![4, 2, 1]])
        );
    }

    #[test]
    fn rectangular_grid() {
        assert_eq!(
            12,
            Solution::min_path_sum(vec![vec![1, 2, 3], vec![4, 5, 6]])
        );
    }

    #[test]
    fn single_cell() {
        assert_eq!(0, Solution::min_path_sum(vec![vec![0]]));
    }
}

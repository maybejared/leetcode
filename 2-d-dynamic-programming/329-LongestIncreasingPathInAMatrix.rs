// 329. Longest Increasing Path In a Matrix — Hard
// https://leetcode.com/problems/longest-increasing-path-in-a-matrix/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn longest_increasing_path(matrix: Vec<Vec<i32>>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            4,
            Solution::longest_increasing_path(vec![vec![1, 2], vec![4, 3]])
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(
            1,
            Solution::longest_increasing_path(vec![vec![7, 7], vec![7, 7]])
        );
    }

    #[test]
    fn case_3() {
        assert_eq!(1, Solution::longest_increasing_path(vec![vec![8]]));
    }
}

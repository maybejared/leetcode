// 74. Search a 2D Matrix — Medium
// https://leetcode.com/problems/search-a-2d-matrix/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn search_matrix(matrix: Vec<Vec<i32>>, target: i32) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert!(Solution::search_matrix(vec![vec![1, 3], vec![6, 9]], 6));
    }

    #[test]
    fn case_2() {
        assert!(!Solution::search_matrix(vec![vec![1, 3], vec![6, 9]], 4));
    }

    #[test]
    fn case_3() {
        assert!(Solution::search_matrix(vec![vec![2]], 2));
    }
}

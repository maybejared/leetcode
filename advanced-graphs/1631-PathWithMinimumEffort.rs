// 1631. Path With Minimum Effort — Medium
// https://leetcode.com/problems/path-with-minimum-effort/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn minimum_effort_path(heights: Vec<Vec<i32>>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn minimize_maximum_edge() {
        assert_eq!(
            2,
            Solution::minimum_effort_path(vec![vec![1, 2, 2], vec![3, 8, 2], vec![5, 3, 5]])
        );
    }

    #[test]
    fn alternative_path() {
        assert_eq!(
            1,
            Solution::minimum_effort_path(vec![vec![1, 2, 3], vec![3, 8, 4], vec![5, 3, 5]])
        );
    }

    #[test]
    fn single_cell() {
        assert_eq!(0, Solution::minimum_effort_path(vec![vec![7]]));
    }
}

// 56. Merge Intervals — Medium
// https://leetcode.com/problems/merge-intervals/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn merge(intervals: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        todo!()
    }
}

#[cfg(test)]
#[path = "../support/assertions.rs"]
mod fixtures;

#[cfg(test)]
mod tests {
    use super::*;
    use fixtures::*;
    #[test]
    fn case_1() {
        assert_unordered(
            vec![vec![1, 7]],
            Solution::merge(vec![vec![5, 7], vec![1, 3], vec![2, 6]]),
        );
    }

    #[test]
    fn case_2() {
        assert_unordered(
            vec![vec![1, 4]],
            Solution::merge(vec![vec![1, 2], vec![2, 4]]),
        );
    }

    #[test]
    fn case_3() {
        assert_unordered(
            vec![vec![1, 2], vec![4, 5]],
            Solution::merge(vec![vec![1, 2], vec![4, 5]]),
        );
    }
}

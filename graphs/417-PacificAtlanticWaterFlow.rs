// 417. Pacific Atlantic Water Flow — Medium
// https://leetcode.com/problems/pacific-atlantic-water-flow/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn pacific_atlantic(heights: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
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
            vec![vec![0, 1], vec![1, 0], vec![1, 1]],
            Solution::pacific_atlantic(vec![vec![1, 2], vec![4, 3]]),
        );
    }

    #[test]
    fn case_2() {
        assert_unordered(vec![vec![0, 0]], Solution::pacific_atlantic(vec![vec![5]]));
    }

    #[test]
    fn case_3() {
        assert_unordered(
            vec![vec![0, 0], vec![0, 1], vec![1, 0], vec![1, 1]],
            Solution::pacific_atlantic(vec![vec![2, 2], vec![2, 2]]),
        );
    }
}

// 1. Two Sum — Easy
// https://leetcode.com/problems/two-sum/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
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
        assert_unordered(vec![1, 2], Solution::two_sum(vec![4, 8, 1], 9));
    }

    #[test]
    fn case_2() {
        assert_unordered(vec![0, 1], Solution::two_sum(vec![5, 5], 10));
    }

    #[test]
    fn case_3() {
        assert_unordered(vec![0, 2], Solution::two_sum(vec![-4, 7, 2], -2));
    }
}

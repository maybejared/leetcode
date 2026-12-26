// 300. Longest Increasing Subsequence — Medium
// https://leetcode.com/problems/longest-increasing-subsequence/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn length_of_lis(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(3, Solution::length_of_lis(vec![4, 1, 3, 2, 5]));
    }

    #[test]
    fn case_2() {
        assert_eq!(1, Solution::length_of_lis(vec![2, 2, 2]));
    }

    #[test]
    fn case_3() {
        assert_eq!(1, Solution::length_of_lis(vec![5, 4, 3]));
    }
}

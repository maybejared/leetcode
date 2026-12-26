// 673. Number of Longest Increasing Subsequence — Medium
// https://leetcode.com/problems/number-of-longest-increasing-subsequence/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn find_number_of_lis(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_longest_subsequences() {
        assert_eq!(2, Solution::find_number_of_lis(vec![1, 3, 5, 4, 7]));
    }

    #[test]
    fn equal_elements_are_separate_subsequences() {
        assert_eq!(5, Solution::find_number_of_lis(vec![2, 2, 2, 2, 2]));
    }

    #[test]
    fn single_increasing_sequence() {
        assert_eq!(1, Solution::find_number_of_lis(vec![1, 2, 3]));
    }
}

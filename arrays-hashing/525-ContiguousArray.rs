// 525. Contiguous Array — Medium
// https://leetcode.com/problems/contiguous-array/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn find_max_length(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn balanced_pair() {
        assert_eq!(2, Solution::find_max_length(vec![0, 1]));
    }

    #[test]
    fn unbalanced_tail() {
        assert_eq!(2, Solution::find_max_length(vec![0, 1, 0]));
    }

    #[test]
    fn whole_array() {
        assert_eq!(6, Solution::find_max_length(vec![0, 0, 1, 0, 1, 1]));
    }

    #[test]
    fn no_match() {
        assert_eq!(0, Solution::find_max_length(vec![1, 1]));
    }
}

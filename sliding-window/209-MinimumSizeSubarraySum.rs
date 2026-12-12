// 209. Minimum Size Subarray Sum — Medium
// https://leetcode.com/problems/minimum-size-subarray-sum/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn min_sub_array_len(target: i32, nums: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shrink_to_three() {
        assert_eq!(3, Solution::min_sub_array_len(7, vec![2, 3, 2, 1]));
    }

    #[test]
    fn shrink_window() {
        assert_eq!(2, Solution::min_sub_array_len(7, vec![2, 3, 1, 2, 4, 3]));
    }

    #[test]
    fn single_element() {
        assert_eq!(1, Solution::min_sub_array_len(4, vec![1, 4, 4]));
    }

    #[test]
    fn impossible() {
        assert_eq!(0, Solution::min_sub_array_len(11, vec![1, 1, 1, 1]));
    }
}

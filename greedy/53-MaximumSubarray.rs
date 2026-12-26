// 53. Maximum Subarray — Medium
// https://leetcode.com/problems/maximum-subarray/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn max_sub_array(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(5, Solution::max_sub_array(vec![-3, 4, -1, 2, -6]));
    }

    #[test]
    fn case_2() {
        assert_eq!(-2, Solution::max_sub_array(vec![-4, -2, -7]));
    }

    #[test]
    fn case_3() {
        assert_eq!(0, Solution::max_sub_array(vec![0]));
    }
}

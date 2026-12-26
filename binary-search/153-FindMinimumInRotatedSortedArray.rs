// 153. Find Minimum In Rotated Sorted Array — Medium
// https://leetcode.com/problems/find-minimum-in-rotated-sorted-array/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn find_min(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(1, Solution::find_min(vec![7, 9, 1, 3, 5]));
    }

    #[test]
    fn case_2() {
        assert_eq!(1, Solution::find_min(vec![1, 2, 3]));
    }

    #[test]
    fn case_3() {
        assert_eq!(8, Solution::find_min(vec![8]));
    }
}

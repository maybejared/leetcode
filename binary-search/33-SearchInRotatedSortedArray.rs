// 33. Search In Rotated Sorted Array — Medium
// https://leetcode.com/problems/search-in-rotated-sorted-array/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn search(nums: Vec<i32>, target: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(3, Solution::search(vec![7, 9, 1, 3, 5], 3));
    }

    #[test]
    fn case_2() {
        assert_eq!(-1, Solution::search(vec![7, 9, 1, 3, 5], 4));
    }

    #[test]
    fn case_3() {
        assert_eq!(0, Solution::search(vec![8], 8));
    }
}

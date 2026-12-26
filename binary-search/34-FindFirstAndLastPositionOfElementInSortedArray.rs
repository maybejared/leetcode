// 34. Find First and Last Position of Element in Sorted Array — Medium
// https://leetcode.com/problems/find-first-and-last-position-of-element-in-sorted-array/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn search_range(nums: Vec<i32>, target: i32) -> Vec<i32> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repeated_target() {
        assert_eq!(
            vec![3, 4],
            Solution::search_range(vec![5, 7, 7, 8, 8, 10], 8)
        );
    }

    #[test]
    fn missing() {
        assert_eq!(
            vec![-1, -1],
            Solution::search_range(vec![5, 7, 7, 8, 8, 10], 6)
        );
    }

    #[test]
    fn empty() {
        assert_eq!(vec![-1, -1], Solution::search_range(vec![], 0));
    }

    #[test]
    fn all_equal() {
        assert_eq!(vec![0, 2], Solution::search_range(vec![2, 2, 2], 2));
    }
}

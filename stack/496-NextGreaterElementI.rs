// 496. Next Greater Element I — Easy
// https://leetcode.com/problems/next-greater-element-i/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn next_greater_element(nums1: Vec<i32>, nums2: Vec<i32>) -> Vec<i32> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mixed_results() {
        assert_eq!(
            vec![-1, 3, -1],
            Solution::next_greater_element(vec![4, 1, 2], vec![1, 3, 4, 2])
        );
    }

    #[test]
    fn increasing_values() {
        assert_eq!(
            vec![3, -1],
            Solution::next_greater_element(vec![2, 4], vec![1, 2, 3, 4])
        );
    }
}

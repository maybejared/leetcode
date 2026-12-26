// 162. Find Peak Element — Medium
// https://leetcode.com/problems/find-peak-element/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn find_peak_element(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn single_peak() {
        assert_eq!(2, Solution::find_peak_element(vec![1, 2, 3, 1]));
    }

    #[test]
    fn multiple_valid_peaks() {
        let nums = vec![1, 2, 1, 3, 5, 6, 4];
        let index = Solution::find_peak_element(nums.clone()) as usize;
        assert!(index < nums.len());
        assert!(index == 0 || nums[index] > nums[index - 1]);
        assert!(index + 1 == nums.len() || nums[index] > nums[index + 1]);
    }

    #[test]
    fn singleton() {
        assert_eq!(0, Solution::find_peak_element(vec![1]));
    }

    #[test]
    fn decreasing() {
        assert_eq!(0, Solution::find_peak_element(vec![3, 2, 1]));
    }
}

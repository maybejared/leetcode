// 16. 3Sum Closest — Medium
// https://leetcode.com/problems/3sum-closest/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn three_sum_closest(nums: Vec<i32>, target: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn closest_sum() {
        assert_eq!(2, Solution::three_sum_closest(vec![-1, 2, 1, -4], 1));
    }

    #[test]
    fn zeros() {
        assert_eq!(0, Solution::three_sum_closest(vec![0, 0, 0], 1));
    }

    #[test]
    fn exact_match() {
        assert_eq!(6, Solution::three_sum_closest(vec![1, 2, 3, 8], 6));
    }
}

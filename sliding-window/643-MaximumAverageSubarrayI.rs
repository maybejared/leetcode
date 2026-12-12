// 643. Maximum Average Subarray I — Easy
// https://leetcode.com/problems/maximum-average-subarray-i/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn find_max_average(nums: Vec<i32>, k: i32) -> f64 {
        todo!()
    }
}

#[cfg(test)]
#[path = "../support/assertions.rs"]
mod fixtures;

#[cfg(test)]
mod tests {
    use super::*;
    use fixtures::*;
    #[test]
    fn mixed_values() {
        assert_near(
            12.75,
            Solution::find_max_average(vec![1, 12, -5, -6, 50, 3], 4),
        );
    }

    #[test]
    fn singleton() {
        assert_near(5.0, Solution::find_max_average(vec![5], 1));
    }

    #[test]
    fn negative_values() {
        assert_near(-2.5, Solution::find_max_average(vec![-4, -2, -3], 2));
    }
}

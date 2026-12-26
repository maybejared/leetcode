// 494. Target Sum — Medium
// https://leetcode.com/problems/target-sum/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn find_target_sum_ways(nums: Vec<i32>, target: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(2, Solution::find_target_sum_ways(vec![1, 2, 1], 2));
    }

    #[test]
    fn case_2() {
        assert_eq!(4, Solution::find_target_sum_ways(vec![0, 0, 1], 1));
    }

    #[test]
    fn case_3() {
        assert_eq!(0, Solution::find_target_sum_ways(vec![2], 1));
    }
}

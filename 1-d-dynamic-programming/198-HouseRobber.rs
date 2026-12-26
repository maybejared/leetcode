// 198. House Robber — Medium
// https://leetcode.com/problems/house-robber/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn rob(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(8, Solution::rob(vec![3, 2, 5, 1]));
    }

    #[test]
    fn case_2() {
        assert_eq!(8, Solution::rob(vec![8]));
    }

    #[test]
    fn case_3() {
        assert_eq!(0, Solution::rob(vec![0, 0]));
    }
}

// 213. House Robber II — Medium
// https://leetcode.com/problems/house-robber-ii/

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
        assert_eq!(5, Solution::rob(vec![5, 1, 5]));
    }

    #[test]
    fn case_2() {
        assert_eq!(7, Solution::rob(vec![2, 3, 2, 4]));
    }

    #[test]
    fn case_3() {
        assert_eq!(8, Solution::rob(vec![8]));
    }
}

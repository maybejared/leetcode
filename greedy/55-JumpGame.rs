// 55. Jump Game — Medium
// https://leetcode.com/problems/jump-game/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn can_jump(nums: Vec<i32>) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert!(Solution::can_jump(vec![2, 0, 1, 0]));
    }

    #[test]
    fn case_2() {
        assert!(!Solution::can_jump(vec![1, 0, 2]));
    }

    #[test]
    fn case_3() {
        assert!(Solution::can_jump(vec![0]));
    }
}

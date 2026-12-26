// 45. Jump Game II — Medium
// https://leetcode.com/problems/jump-game-ii/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn jump(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(2, Solution::jump(vec![2, 3, 1, 1, 4]));
    }

    #[test]
    fn case_2() {
        assert_eq!(3, Solution::jump(vec![1, 1, 1, 1]));
    }

    #[test]
    fn case_3() {
        assert_eq!(0, Solution::jump(vec![0]));
    }
}

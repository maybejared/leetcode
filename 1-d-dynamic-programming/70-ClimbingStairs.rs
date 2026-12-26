// 70. Climbing Stairs — Easy
// https://leetcode.com/problems/climbing-stairs/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn climb_stairs(n: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(1, Solution::climb_stairs(1));
    }

    #[test]
    fn case_2() {
        assert_eq!(5, Solution::climb_stairs(4));
    }

    #[test]
    fn case_3() {
        assert_eq!(13, Solution::climb_stairs(6));
    }
}

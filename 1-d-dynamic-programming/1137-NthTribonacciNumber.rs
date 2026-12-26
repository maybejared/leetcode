// 1137. N-th Tribonacci Number — Easy
// https://leetcode.com/problems/n-th-tribonacci-number/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn tribonacci(n: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn base_zero() {
        assert_eq!(0, Solution::tribonacci(0));
    }

    #[test]
    fn base_one() {
        assert_eq!(1, Solution::tribonacci(1));
    }

    #[test]
    fn base_two() {
        assert_eq!(1, Solution::tribonacci(2));
    }

    #[test]
    fn recurrence() {
        assert_eq!(4, Solution::tribonacci(4));
        assert_eq!(1389537, Solution::tribonacci(25));
    }
}

// 201. Bitwise AND of Numbers Range — Medium
// https://leetcode.com/problems/bitwise-and-of-numbers-range/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn range_bitwise_and(left: i32, right: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shared_prefix() {
        assert_eq!(4, Solution::range_bitwise_and(5, 7));
    }

    #[test]
    fn zero_range() {
        assert_eq!(0, Solution::range_bitwise_and(0, 0));
    }

    #[test]
    fn large_range() {
        assert_eq!(0, Solution::range_bitwise_and(1, i32::MAX));
    }

    #[test]
    fn singleton() {
        assert_eq!(12, Solution::range_bitwise_and(12, 12));
    }
}

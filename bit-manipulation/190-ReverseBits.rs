// 190. Reverse Bits — Easy
// https://leetcode.com/problems/reverse-bits/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn reverse_bits(n: u32) -> u32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(1 << 31, Solution::reverse_bits(1));
    }

    #[test]
    fn case_2() {
        assert_eq!(0, Solution::reverse_bits(0));
    }

    #[test]
    fn case_3() {
        assert_eq!(u32::MAX, Solution::reverse_bits(u32::MAX));
    }

    #[test]
    fn case_4() {
        assert_eq!(1, Solution::reverse_bits(1 << 31));
    }
}

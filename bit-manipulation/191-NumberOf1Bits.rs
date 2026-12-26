// 191. Number of 1 Bits — Easy
// https://leetcode.com/problems/number-of-1-bits/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn hamming_weight(n: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(3, Solution::hamming_weight(13));
    }

    #[test]
    fn case_2() {
        assert_eq!(1, Solution::hamming_weight(1));
    }

    #[test]
    fn case_3() {
        assert_eq!(31, Solution::hamming_weight(i32::MAX));
    }
}

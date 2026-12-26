// 91. Decode Ways — Medium
// https://leetcode.com/problems/decode-ways/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn num_decodings(s: String) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(3, Solution::num_decodings("121".to_string()));
    }

    #[test]
    fn case_2() {
        assert_eq!(0, Solution::num_decodings("06".to_string()));
    }

    #[test]
    fn case_3() {
        assert_eq!(1, Solution::num_decodings("2101".to_string()));
    }

    #[test]
    fn case_4() {
        assert_eq!(0, Solution::num_decodings("0".to_string()));
    }
}

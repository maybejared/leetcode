// 1143. Longest Common Subsequence — Medium
// https://leetcode.com/problems/longest-common-subsequence/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn longest_common_subsequence(text1: String, text2: String) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            3,
            Solution::longest_common_subsequence("axbycz".to_string(), "abc".to_string())
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(
            0,
            Solution::longest_common_subsequence("abc".to_string(), "xyz".to_string())
        );
    }

    #[test]
    fn case_3() {
        assert_eq!(
            2,
            Solution::longest_common_subsequence("aaaa".to_string(), "aa".to_string())
        );
    }
}

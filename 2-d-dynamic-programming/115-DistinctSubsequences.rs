// 115. Distinct Subsequences — Hard
// https://leetcode.com/problems/distinct-subsequences/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn num_distinct(s: String, t: String) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            4,
            Solution::num_distinct("ababa".to_string(), "aba".to_string())
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(
            6,
            Solution::num_distinct("aaaa".to_string(), "aa".to_string())
        );
    }

    #[test]
    fn case_3() {
        assert_eq!(
            0,
            Solution::num_distinct("abc".to_string(), "abcd".to_string())
        );
    }
}

// 10. Regular Expression Matching — Hard
// https://leetcode.com/problems/regular-expression-matching/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn is_match(s: String, p: String) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert!(Solution::is_match("aab".to_string(), "c*a*b".to_string()));
    }

    #[test]
    fn case_2() {
        assert!(Solution::is_match("abc".to_string(), ".*".to_string()));
    }

    #[test]
    fn case_3() {
        assert!(!Solution::is_match("ab".to_string(), ".*c".to_string()));
    }

    #[test]
    fn case_4() {
        assert!(!Solution::is_match("aaa".to_string(), "a".to_string()));
    }
}

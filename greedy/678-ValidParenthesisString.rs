// 678. Valid Parenthesis String — Medium
// https://leetcode.com/problems/valid-parenthesis-string/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn check_valid_string(s: String) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert!(Solution::check_valid_string("(*))".to_string()));
    }

    #[test]
    fn case_2() {
        assert!(!Solution::check_valid_string("(((*)".to_string()));
    }

    #[test]
    fn case_3() {
        assert!(Solution::check_valid_string("*".to_string()));
    }

    #[test]
    fn case_4() {
        assert!(!Solution::check_valid_string(")*(".to_string()));
    }
}

// 20. Valid Parentheses — Easy
// https://leetcode.com/problems/valid-parentheses/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn is_valid(s: String) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert!(Solution::is_valid("{[()]}".to_string()));
    }

    #[test]
    fn case_2() {
        assert!(!Solution::is_valid("([)]".to_string()));
    }

    #[test]
    fn case_3() {
        assert!(!Solution::is_valid("(".to_string()));
    }

    #[test]
    fn case_4() {
        assert!(!Solution::is_valid("]".to_string()));
    }
}

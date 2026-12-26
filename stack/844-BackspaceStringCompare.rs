// 844. Backspace String Compare — Easy
// https://leetcode.com/problems/backspace-string-compare/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn backspace_compare(s: String, t: String) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn same_result() {
        assert!(Solution::backspace_compare(
            "ab#c".to_string(),
            "ad#c".to_string()
        ));
    }

    #[test]
    fn empty_results() {
        assert!(Solution::backspace_compare(
            "ab##".to_string(),
            "c#d#".to_string()
        ));
    }

    #[test]
    fn different_result() {
        assert!(!Solution::backspace_compare(
            "a#c".to_string(),
            "b".to_string()
        ));
    }

    #[test]
    fn leading_backspaces() {
        assert!(Solution::backspace_compare(
            "###a".to_string(),
            "a".to_string()
        ));
    }
}

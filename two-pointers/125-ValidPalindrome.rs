// 125. Valid Palindrome — Easy
// https://leetcode.com/problems/valid-palindrome/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn is_palindrome(s: String) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert!(Solution::is_palindrome(
            "Was it a car or a cat I saw?".to_string()
        ));
    }

    #[test]
    fn case_2() {
        assert!(!Solution::is_palindrome("0P".to_string()));
    }

    #[test]
    fn case_3() {
        assert!(Solution::is_palindrome("...".to_string()));
    }
}

// 9. Palindrome Number — Easy
// https://leetcode.com/problems/palindrome-number/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn is_palindrome(x: i32) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn palindrome() {
        assert!(Solution::is_palindrome(121));
    }

    #[test]
    fn negative() {
        assert!(!Solution::is_palindrome(-121));
    }

    #[test]
    fn trailing_zero() {
        assert!(!Solution::is_palindrome(10));
    }

    #[test]
    fn zero() {
        assert!(Solution::is_palindrome(0));
    }

    #[test]
    fn large_non_palindrome() {
        assert!(!Solution::is_palindrome(i32::MAX));
    }
}

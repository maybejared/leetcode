// 5. Longest Palindromic Substring — Medium
// https://leetcode.com/problems/longest-palindromic-substring/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn longest_palindrome(s: String) -> String {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn either_tied_answer() {
        let result = Solution::longest_palindrome("babad".to_string());
        assert!(result == "bab" || result == "aba");
    }

    #[test]
    fn even_length() {
        assert_eq!(
            "abba".to_string(),
            Solution::longest_palindrome("xabbay".to_string())
        );
    }

    #[test]
    fn singleton() {
        assert_eq!(
            "q".to_string(),
            Solution::longest_palindrome("q".to_string())
        );
    }
}

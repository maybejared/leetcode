// 647. Palindromic Substrings — Medium
// https://leetcode.com/problems/palindromic-substrings/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn count_substrings(s: String) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(4, Solution::count_substrings("aba".to_string()));
    }

    #[test]
    fn case_2() {
        assert_eq!(10, Solution::count_substrings("aaaa".to_string()));
    }

    #[test]
    fn case_3() {
        assert_eq!(3, Solution::count_substrings("xyz".to_string()));
    }
}

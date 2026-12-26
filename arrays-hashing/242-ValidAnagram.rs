// 242. Valid Anagram — Easy
// https://leetcode.com/problems/valid-anagram/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn is_anagram(s: String, t: String) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert!(Solution::is_anagram(
            "silent".to_string(),
            "listen".to_string()
        ));
    }

    #[test]
    fn case_2() {
        assert!(!Solution::is_anagram("aab".to_string(), "abb".to_string()));
    }

    #[test]
    fn case_3() {
        assert!(!Solution::is_anagram("ab".to_string(), "a".to_string()));
    }
}

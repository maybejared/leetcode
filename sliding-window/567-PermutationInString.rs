// 567. Permutation In String — Medium
// https://leetcode.com/problems/permutation-in-string/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn check_inclusion(s1: String, s2: String) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert!(Solution::check_inclusion(
            "abc".to_string(),
            "zzcabx".to_string()
        ));
    }

    #[test]
    fn case_2() {
        assert!(!Solution::check_inclusion(
            "aab".to_string(),
            "abca".to_string()
        ));
    }

    #[test]
    fn case_3() {
        assert!(Solution::check_inclusion("a".to_string(), "a".to_string()));
    }
}

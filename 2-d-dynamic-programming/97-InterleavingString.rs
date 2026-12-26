// 97. Interleaving String — Medium
// https://leetcode.com/problems/interleaving-string/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn is_interleave(s1: String, s2: String, s3: String) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert!(Solution::is_interleave(
            "ab".to_string(),
            "cd".to_string(),
            "acbd".to_string()
        ));
    }

    #[test]
    fn case_2() {
        assert!(!Solution::is_interleave(
            "ab".to_string(),
            "cd".to_string(),
            "adbc".to_string()
        ));
    }

    #[test]
    fn case_3() {
        assert!(Solution::is_interleave(
            "".to_string(),
            "".to_string(),
            "".to_string()
        ));
    }

    #[test]
    fn case_4() {
        assert!(!Solution::is_interleave(
            "a".to_string(),
            "b".to_string(),
            "a".to_string()
        ));
    }
}

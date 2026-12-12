// 76. Minimum Window Substring — Hard
// https://leetcode.com/problems/minimum-window-substring/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn min_window(s: String, t: String) -> String {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            "aec".to_string(),
            Solution::min_window("cabefgecdaecf".to_string(), "cae".to_string())
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(
            "".to_string(),
            Solution::min_window("a".to_string(), "aa".to_string())
        );
    }

    #[test]
    fn case_3() {
        assert_eq!(
            "aab".to_string(),
            Solution::min_window("aaab".to_string(), "aab".to_string())
        );
    }
}

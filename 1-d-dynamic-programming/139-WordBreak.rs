// 139. Word Break — Medium
// https://leetcode.com/problems/word-break/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn word_break(s: String, word_dict: Vec<String>) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert!(Solution::word_break(
            "applepieapple".to_string(),
            vec!["apple".to_string(), "pie".to_string()]
        ));
    }

    #[test]
    fn case_2() {
        assert!(!Solution::word_break(
            "catsandog".to_string(),
            vec![
                "cats".to_string(),
                "dog".to_string(),
                "sand".to_string(),
                "and".to_string(),
                "cat".to_string()
            ]
        ));
    }

    #[test]
    fn case_3() {
        assert!(Solution::word_break(
            "aaaa".to_string(),
            vec!["aa".to_string()]
        ));
    }
}

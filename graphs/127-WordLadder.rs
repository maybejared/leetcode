// 127. Word Ladder — Hard
// https://leetcode.com/problems/word-ladder/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn ladder_length(begin_word: String, end_word: String, word_list: Vec<String>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            4,
            Solution::ladder_length(
                "cat".to_string(),
                "dog".to_string(),
                vec!["cot".to_string(), "cog".to_string(), "dog".to_string()]
            )
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(
            0,
            Solution::ladder_length(
                "cat".to_string(),
                "dog".to_string(),
                vec!["cot".to_string(), "cog".to_string()]
            )
        );
    }

    #[test]
    fn case_3() {
        assert_eq!(
            2,
            Solution::ladder_length(
                "a".to_string(),
                "c".to_string(),
                vec!["a".to_string(), "b".to_string(), "c".to_string()]
            )
        );
    }
}

// 648. Replace Words — Medium
// https://leetcode.com/problems/replace-words/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn replace_words(dictionary: Vec<String>, sentence: String) -> String {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replace_roots() {
        assert_eq!(
            "the cat was rat by the bat".to_string(),
            Solution::replace_words(
                vec!["cat".to_string(), "bat".to_string(), "rat".to_string()],
                "the cattle was rattled by the battery".to_string()
            )
        );
    }

    #[test]
    fn shortest_root_wins() {
        assert_eq!(
            "a a b c".to_string(),
            Solution::replace_words(
                vec![
                    "a".to_string(),
                    "aa".to_string(),
                    "b".to_string(),
                    "c".to_string()
                ],
                "aadsfasf absbs bbab cadsfafs".to_string()
            )
        );
    }

    #[test]
    fn no_matching_root() {
        assert_eq!(
            "hello world".to_string(),
            Solution::replace_words(vec!["cat".to_string()], "hello world".to_string())
        );
    }
}

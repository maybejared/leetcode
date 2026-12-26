// 212. Word Search II — Hard
// https://leetcode.com/problems/word-search-ii/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn find_words(board: Vec<Vec<char>>, words: Vec<String>) -> Vec<String> {
        todo!()
    }
}

#[cfg(test)]
#[path = "../support/assertions.rs"]
mod fixtures;

#[cfg(test)]
mod tests {
    use super::*;
    use fixtures::*;
    #[test]
    fn case_1() {
        assert_unordered(
            vec!["ab".to_string(), "ac".to_string(), "bd".to_string()],
            Solution::find_words(
                chars(&["ab", "cd"]),
                vec![
                    "ab".to_string(),
                    "ac".to_string(),
                    "bd".to_string(),
                    "abcd".to_string(),
                ],
            ),
        );
    }

    #[test]
    fn case_2() {
        assert_unordered(
            vec!["aa".to_string(), "aaa".to_string(), "aaaa".to_string()],
            Solution::find_words(
                chars(&["aa", "aa"]),
                vec![
                    "aa".to_string(),
                    "aaa".to_string(),
                    "aaaa".to_string(),
                    "aaaaa".to_string(),
                ],
            ),
        );
    }

    #[test]
    fn case_3() {
        assert_unordered(
            Vec::<String>::new(),
            Solution::find_words(chars(&["x"]), vec!["y".to_string(), "xx".to_string()]),
        );
    }
}

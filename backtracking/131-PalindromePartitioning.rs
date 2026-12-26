// 131. Palindrome Partitioning — Medium
// https://leetcode.com/problems/palindrome-partitioning/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn partition(s: String) -> Vec<Vec<String>> {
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
            vec![
                vec!["a".to_string(), "b".to_string(), "a".to_string()],
                vec!["aba".to_string()],
            ],
            Solution::partition("aba".to_string()),
        );
    }

    #[test]
    fn case_2() {
        assert_unordered(
            vec![
                vec!["a".to_string(), "a".to_string()],
                vec!["aa".to_string()],
            ],
            Solution::partition("aa".to_string()),
        );
    }

    #[test]
    fn case_3() {
        assert_unordered(
            vec![vec!["a".to_string(), "b".to_string()]],
            Solution::partition("ab".to_string()),
        );
    }
}

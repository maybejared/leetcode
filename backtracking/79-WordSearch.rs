// 79. Word Search — Medium
// https://leetcode.com/problems/word-search/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn exist(board: Vec<Vec<char>>, word: String) -> bool {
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
        assert!(Solution::exist(chars(&["AB", "CD"]), "ABD".to_string()));
    }

    #[test]
    fn case_2() {
        assert!(!Solution::exist(chars(&["AB", "CD"]), "ABA".to_string()));
    }

    #[test]
    fn case_3() {
        assert!(Solution::exist(chars(&["X"]), "X".to_string()));
    }
}

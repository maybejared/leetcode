// 22. Generate Parentheses — Medium
// https://leetcode.com/problems/generate-parentheses/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn generate_parenthesis(n: i32) -> Vec<String> {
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
        assert_unordered(vec!["()".to_string()], Solution::generate_parenthesis(1));
    }

    #[test]
    fn case_2() {
        assert_unordered(
            vec!["(())".to_string(), "()()".to_string()],
            Solution::generate_parenthesis(2),
        );
    }

    #[test]
    fn case_3() {
        assert_unordered(
            vec![
                "((()))".to_string(),
                "(()())".to_string(),
                "(())()".to_string(),
                "()(())".to_string(),
                "()()()".to_string(),
            ],
            Solution::generate_parenthesis(3),
        );
    }
}

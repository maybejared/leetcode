// 150. Evaluate Reverse Polish Notation — Medium
// https://leetcode.com/problems/evaluate-reverse-polish-notation/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn eval_rpn(tokens: Vec<String>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            14,
            Solution::eval_rpn(vec![
                "4".to_string(),
                "3".to_string(),
                "+".to_string(),
                "2".to_string(),
                "*".to_string()
            ])
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(
            -2,
            Solution::eval_rpn(vec!["7".to_string(), "-3".to_string(), "/".to_string()])
        );
    }

    #[test]
    fn case_3() {
        assert_eq!(5, Solution::eval_rpn(vec!["5".to_string()]));
    }
}

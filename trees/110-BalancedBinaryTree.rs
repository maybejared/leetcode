// 110. Balanced Binary Tree — Easy
// https://leetcode.com/problems/balanced-binary-tree/

#[path = "../support/tree.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn is_balanced(root: Tree) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert!(Solution::is_balanced(tree(&[
            Some(1),
            Some(2),
            Some(3),
            Some(4)
        ])));
    }

    #[test]
    fn case_2() {
        assert!(!Solution::is_balanced(tree(&[
            Some(1),
            Some(2),
            None,
            Some(3)
        ])));
    }

    #[test]
    fn case_3() {
        assert!(Solution::is_balanced(None));
    }
}

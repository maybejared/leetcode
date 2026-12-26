// 98. Validate Binary Search Tree — Medium
// https://leetcode.com/problems/validate-binary-search-tree/

#[path = "../support/tree.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn is_valid_bst(root: Tree) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert!(Solution::is_valid_bst(tree(&[
            Some(5),
            Some(2),
            Some(8),
            Some(1),
            Some(3),
            Some(7),
            Some(9)
        ])));
    }

    #[test]
    fn case_2() {
        assert!(!Solution::is_valid_bst(tree(&[
            Some(5),
            Some(2),
            Some(8),
            None,
            None,
            Some(4),
            Some(9)
        ])));
    }

    #[test]
    fn case_3() {
        assert!(!Solution::is_valid_bst(tree(&[Some(2), Some(2), Some(3)])));
    }

    #[test]
    fn case_4() {
        assert!(Solution::is_valid_bst(tree(&[
            Some(i32::MIN),
            None,
            Some(i32::MAX)
        ])));
    }
}

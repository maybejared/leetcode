// 572. Subtree of Another Tree — Easy
// https://leetcode.com/problems/subtree-of-another-tree/

#[path = "../support/tree.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn is_subtree(root: Tree, sub_root: Tree) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert!(Solution::is_subtree(
            tree(&[Some(4), Some(2), Some(7), Some(1), Some(3)]),
            tree(&[Some(2), Some(1), Some(3)])
        ));
    }

    #[test]
    fn case_2() {
        assert!(!Solution::is_subtree(
            tree(&[Some(4), Some(2), Some(7), Some(1), Some(3)]),
            tree(&[Some(2), Some(1)])
        ));
    }

    #[test]
    fn case_3() {
        assert!(Solution::is_subtree(tree(&[Some(1)]), tree(&[Some(1)])));
    }
}

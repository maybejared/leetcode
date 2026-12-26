// 94. Binary Tree Inorder Traversal — Easy
// https://leetcode.com/problems/binary-tree-inorder-traversal/

#[path = "../support/tree.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn inorder_traversal(root: Tree) -> Vec<i32> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn right_subtree() {
        assert_eq!(
            vec![1, 3, 2],
            Solution::inorder_traversal(tree(&[Some(1), None, Some(2), Some(3)]))
        );
    }

    #[test]
    fn both_subtrees() {
        assert_eq!(
            vec![1, 2, 3],
            Solution::inorder_traversal(tree(&[Some(2), Some(1), Some(3)]))
        );
    }

    #[test]
    fn empty() {
        assert_eq!(Vec::<i32>::new(), Solution::inorder_traversal(None));
    }
}

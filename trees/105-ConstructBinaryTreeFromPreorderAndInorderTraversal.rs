// 105. Construct Binary Tree From Preorder And Inorder Traversal — Medium
// https://leetcode.com/problems/construct-binary-tree-from-preorder-and-inorder-traversal/

#[path = "../support/tree.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn build_tree(preorder: Vec<i32>, inorder: Vec<i32>) -> Tree {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            tree(&[Some(5), Some(2), Some(8), Some(1)]),
            Solution::build_tree(vec![5, 2, 1, 8], vec![1, 2, 5, 8])
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(tree(&[Some(7)]), Solution::build_tree(vec![7], vec![7]));
    }

    #[test]
    fn case_3() {
        assert_eq!(
            tree(&[Some(1), None, Some(2), None, Some(3)]),
            Solution::build_tree(vec![1, 2, 3], vec![1, 2, 3])
        );
    }
}

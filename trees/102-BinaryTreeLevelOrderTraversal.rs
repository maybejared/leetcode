// 102. Binary Tree Level Order Traversal — Medium
// https://leetcode.com/problems/binary-tree-level-order-traversal/

#[path = "../support/tree.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn level_order(root: Tree) -> Vec<Vec<i32>> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            vec![vec![5], vec![2, 8], vec![3]],
            Solution::level_order(tree(&[Some(5), Some(2), Some(8), None, Some(3)]))
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(vec![vec![1]], Solution::level_order(tree(&[Some(1)])));
    }

    #[test]
    fn case_3() {
        assert_eq!(Vec::<Vec<i32>>::new(), Solution::level_order(None));
    }
}

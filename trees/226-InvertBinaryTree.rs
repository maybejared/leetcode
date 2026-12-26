// 226. Invert Binary Tree — Easy
// https://leetcode.com/problems/invert-binary-tree/

#[path = "../support/tree.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn invert_tree(root: Tree) -> Tree {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            tree(&[Some(5), Some(8), Some(2), None, None, Some(3), Some(1)]),
            Solution::invert_tree(tree(&[Some(5), Some(2), Some(8), Some(1), Some(3)]))
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(tree(&[Some(4)]), Solution::invert_tree(tree(&[Some(4)])));
    }

    #[test]
    fn case_3() {
        assert_eq!(None, Solution::invert_tree(None));
    }
}

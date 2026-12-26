// 543. Diameter of Binary Tree — Easy
// https://leetcode.com/problems/diameter-of-binary-tree/

#[path = "../support/tree.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn diameter_of_binary_tree(root: Tree) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            3,
            Solution::diameter_of_binary_tree(tree(&[Some(1), Some(2), Some(3), Some(4), Some(5)]))
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(0, Solution::diameter_of_binary_tree(tree(&[Some(1)])));
    }

    #[test]
    fn case_3() {
        assert_eq!(
            3,
            Solution::diameter_of_binary_tree(tree(&[
                Some(1),
                Some(2),
                None,
                Some(3),
                None,
                Some(4)
            ]))
        );
    }
}

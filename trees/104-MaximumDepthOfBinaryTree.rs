// 104. Maximum Depth of Binary Tree — Easy
// https://leetcode.com/problems/maximum-depth-of-binary-tree/

#[path = "../support/tree.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn max_depth(root: Tree) -> i32 {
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
            Solution::max_depth(tree(&[Some(1), Some(2), Some(3), None, Some(4)]))
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(1, Solution::max_depth(tree(&[Some(1)])));
    }

    #[test]
    fn case_3() {
        assert_eq!(0, Solution::max_depth(None));
    }
}

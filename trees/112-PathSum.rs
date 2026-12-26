// 112. Path Sum — Easy
// https://leetcode.com/problems/path-sum/

#[path = "../support/tree.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn has_path_sum(root: Tree, target_sum: i32) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn root_to_leaf() {
        assert!(Solution::has_path_sum(
            tree(&[
                Some(5),
                Some(4),
                Some(8),
                Some(11),
                None,
                Some(13),
                Some(4),
                Some(7),
                Some(2),
                None,
                None,
                None,
                Some(1)
            ]),
            22
        ));
    }

    #[test]
    fn must_reach_leaf() {
        assert!(!Solution::has_path_sum(tree(&[Some(1), Some(2)]), 1));
    }

    #[test]
    fn empty() {
        assert!(!Solution::has_path_sum(None, 0));
    }

    #[test]
    fn negative_values() {
        assert!(Solution::has_path_sum(
            tree(&[Some(-2), None, Some(-3)]),
            -5
        ));
    }
}

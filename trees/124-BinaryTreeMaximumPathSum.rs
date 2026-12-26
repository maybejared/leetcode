// 124. Binary Tree Maximum Path Sum — Hard
// https://leetcode.com/problems/binary-tree-maximum-path-sum/

#[path = "../support/tree.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn max_path_sum(root: Tree) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            21,
            Solution::max_path_sum(tree(&[
                Some(-5),
                Some(4),
                Some(8),
                None,
                None,
                Some(6),
                Some(7)
            ]))
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(
            -1,
            Solution::max_path_sum(tree(&[Some(-3), Some(-4), Some(-1)]))
        );
    }

    #[test]
    fn case_3() {
        assert_eq!(5, Solution::max_path_sum(tree(&[Some(5)])));
    }
}

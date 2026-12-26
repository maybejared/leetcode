// 1448. Count Good Nodes In Binary Tree — Medium
// https://leetcode.com/problems/count-good-nodes-in-binary-tree/

#[path = "../support/tree.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn good_nodes(root: Tree) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            4,
            Solution::good_nodes(tree(&[
                Some(4),
                Some(2),
                Some(6),
                Some(5),
                Some(1),
                Some(3),
                Some(7)
            ]))
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(3, Solution::good_nodes(tree(&[Some(2), Some(2), Some(2)])));
    }

    #[test]
    fn case_3() {
        assert_eq!(
            2,
            Solution::good_nodes(tree(&[Some(-3), Some(-4), Some(-2)]))
        );
    }
}

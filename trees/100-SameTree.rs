// 100. Same Tree — Easy
// https://leetcode.com/problems/same-tree/

#[path = "../support/tree.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn is_same_tree(p: Tree, q: Tree) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert!(Solution::is_same_tree(
            tree(&[Some(1), Some(2), Some(3)]),
            tree(&[Some(1), Some(2), Some(3)])
        ));
    }

    #[test]
    fn case_2() {
        assert!(!Solution::is_same_tree(
            tree(&[Some(1), Some(2)]),
            tree(&[Some(1), None, Some(2)])
        ));
    }

    #[test]
    fn case_3() {
        assert!(Solution::is_same_tree(None, None));
    }
}

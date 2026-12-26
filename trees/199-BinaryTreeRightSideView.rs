// 199. Binary Tree Right Side View — Medium
// https://leetcode.com/problems/binary-tree-right-side-view/

#[path = "../support/tree.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn right_side_view(root: Tree) -> Vec<i32> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            vec![5, 8, 3],
            Solution::right_side_view(tree(&[Some(5), Some(2), Some(8), None, Some(3)]))
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(
            vec![1, 2, 3],
            Solution::right_side_view(tree(&[Some(1), Some(2), None, Some(3)]))
        );
    }

    #[test]
    fn case_3() {
        assert_eq!(Vec::<i32>::new(), Solution::right_side_view(None));
    }
}

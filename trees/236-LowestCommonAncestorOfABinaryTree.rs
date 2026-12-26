// 236. Lowest Common Ancestor of a Binary Tree — Medium
// https://leetcode.com/problems/lowest-common-ancestor-of-a-binary-tree/

#[path = "../support/tree.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn lowest_common_ancestor(root: Tree, p: Tree, q: Tree) -> Tree {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn different_branches() {
        let root = tree(&[
            Some(3),
            Some(5),
            Some(1),
            Some(6),
            Some(2),
            Some(0),
            Some(8),
            None,
            None,
            Some(7),
            Some(4),
        ])
        .unwrap();
        let p = root.clone().borrow().left.clone().unwrap();
        let q = root.clone().borrow().right.clone().unwrap();
        let expected = root.clone();
        let found = Solution::lowest_common_ancestor(Some(root), Some(p), Some(q)).unwrap();
        assert!(std::rc::Rc::ptr_eq(&found, &expected));
    }

    #[test]
    fn one_node_is_ancestor() {
        let root = tree(&[
            Some(3),
            Some(5),
            Some(1),
            Some(6),
            Some(2),
            Some(0),
            Some(8),
            None,
            None,
            Some(7),
            Some(4),
        ])
        .unwrap();
        let p = root.clone().borrow().left.clone().unwrap();
        let q = root
            .clone()
            .borrow()
            .left
            .clone()
            .unwrap()
            .borrow()
            .right
            .clone()
            .unwrap()
            .borrow()
            .right
            .clone()
            .unwrap();
        let expected = root.clone().borrow().left.clone().unwrap();
        let found = Solution::lowest_common_ancestor(Some(root), Some(p), Some(q)).unwrap();
        assert!(std::rc::Rc::ptr_eq(&found, &expected));
    }
}

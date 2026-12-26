// 235. Lowest Common Ancestor of a Binary Search Tree — Medium
// https://leetcode.com/problems/lowest-common-ancestor-of-a-binary-search-tree/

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
    fn split_at_root() {
        let root = tree(&[
            Some(5),
            Some(2),
            Some(8),
            Some(1),
            Some(3),
            Some(7),
            Some(9),
        ])
        .unwrap();
        let p = root.clone().borrow().left.clone().unwrap();
        let q = root.clone().borrow().right.clone().unwrap();
        let expected = root.clone();
        let found = Solution::lowest_common_ancestor(Some(root), Some(p), Some(q)).unwrap();
        assert!(std::rc::Rc::ptr_eq(&found, &expected));
    }

    #[test]
    fn same_branch() {
        let root = tree(&[Some(5), Some(2), Some(8), Some(1), Some(3)]).unwrap();
        let p = root
            .clone()
            .borrow()
            .left
            .clone()
            .unwrap()
            .borrow()
            .left
            .clone()
            .unwrap();
        let q = root
            .clone()
            .borrow()
            .left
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

    #[test]
    fn ancestor_is_target() {
        let root = tree(&[Some(5), Some(2), Some(8), Some(1), Some(3)]).unwrap();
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
            .unwrap();
        let expected = root.clone().borrow().left.clone().unwrap();
        let found = Solution::lowest_common_ancestor(Some(root), Some(p), Some(q)).unwrap();
        assert!(std::rc::Rc::ptr_eq(&found, &expected));
    }
}

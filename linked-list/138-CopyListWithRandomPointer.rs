// 138. Copy List With Random Pointer — Medium
// https://leetcode.com/problems/copy-list-with-random-pointer/

#[path = "../support/random_node.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn copy_random_list(node: RandomList) -> RandomList {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cross_and_self_references() {
        let a = Node::new(4);
        let b = Node::new(9);
        let c = Node::new(4);
        a.borrow_mut().next = Some(b.clone());
        b.borrow_mut().next = Some(c.clone());
        a.borrow_mut().random = Some(c.clone());
        b.borrow_mut().random = Some(b.clone());
        c.borrow_mut().random = Some(a.clone());
        let first = Solution::copy_random_list(Some(a.clone())).unwrap();
        let second = first.borrow().next.clone().unwrap();
        let third = second.borrow().next.clone().unwrap();
        assert!(third.borrow().next.is_none());
        for copy in [&first, &second, &third] {
            for original in [&a, &b, &c] {
                assert!(!std::rc::Rc::ptr_eq(copy, original));
            }
        }
        for (node, value, target) in [
            (&first, 4, &third),
            (&second, 9, &second),
            (&third, 4, &first),
        ] {
            assert_eq!(node.borrow().val, value);
            assert!(std::rc::Rc::ptr_eq(
                node.borrow().random.as_ref().unwrap(),
                target
            ));
        }
    }

    #[test]
    fn null_random() {
        let a = Node::new(3);
        let copy = Solution::copy_random_list(Some(a.clone())).unwrap();
        assert!(!std::rc::Rc::ptr_eq(&copy, &a));
        assert_eq!(copy.borrow().val, 3);
        assert!(copy.borrow().random.is_none() && copy.borrow().next.is_none());
    }

    #[test]
    fn empty() {
        assert!(Solution::copy_random_list(None).is_none());
    }
}

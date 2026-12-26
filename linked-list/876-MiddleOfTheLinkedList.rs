// 876. Middle of the Linked List — Easy
// https://leetcode.com/problems/middle-of-the-linked-list/

#[path = "../support/shared_list.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn middle_node(head: SharedList) -> SharedList {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn odd_length_identity() {
        let head = shared_list(&[1, 2, 3, 4, 5]).unwrap();
        let expected = head
            .borrow()
            .next
            .as_ref()
            .unwrap()
            .borrow()
            .next
            .clone()
            .unwrap();
        let middle = Solution::middle_node(Some(head)).unwrap();
        assert!(std::rc::Rc::ptr_eq(&middle, &expected));
    }

    #[test]
    fn even_length_second_middle() {
        let head = shared_list(&[1, 2, 3, 4]).unwrap();
        let expected = head
            .borrow()
            .next
            .as_ref()
            .unwrap()
            .borrow()
            .next
            .clone()
            .unwrap();
        let middle = Solution::middle_node(Some(head)).unwrap();
        assert!(std::rc::Rc::ptr_eq(&middle, &expected));
    }

    #[test]
    fn singleton_identity() {
        let head = shared_list(&[9]).unwrap();
        let expected = head.clone();
        let middle = Solution::middle_node(Some(head)).unwrap();
        assert!(std::rc::Rc::ptr_eq(&middle, &expected));
    }
}

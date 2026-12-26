// 160. Intersection of Two Linked Lists — Easy
// https://leetcode.com/problems/intersection-of-two-linked-lists/

#[path = "../support/shared_list.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn get_intersection_node(head_a: SharedList, head_b: SharedList) -> SharedList {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shared_tail() {
        let common = shared_list(&[8, 4, 5]).unwrap();
        let a = shared_list(&[1]).unwrap();
        a.borrow_mut().next = Some(common.clone());
        let b = shared_list(&[2, 3]).unwrap();
        b.borrow().next.as_ref().unwrap().borrow_mut().next = Some(common.clone());
        let found = Solution::get_intersection_node(Some(a), Some(b)).unwrap();
        assert!(std::rc::Rc::ptr_eq(&found, &common));
    }

    #[test]
    fn equal_values_without_shared_nodes() {
        assert!(
            Solution::get_intersection_node(shared_list(&[1, 2]), shared_list(&[1, 2])).is_none()
        );
    }

    #[test]
    fn empty_list() {
        assert!(Solution::get_intersection_node(None, shared_list(&[1])).is_none());
    }
}

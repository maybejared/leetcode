// 142. Linked List Cycle II — Medium
// https://leetcode.com/problems/linked-list-cycle-ii/

#[path = "../support/shared_list.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn detect_cycle(head: SharedList) -> SharedList {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cycle_to_middle() {
        let head = shared_list(&[3, 2, 0, -4]).unwrap();
        let entry = head.borrow().next.clone().unwrap();
        let tail = entry
            .borrow()
            .next
            .clone()
            .unwrap()
            .borrow()
            .next
            .clone()
            .unwrap();
        tail.borrow_mut().next = Some(entry.clone());
        let found = Solution::detect_cycle(Some(head)).unwrap();
        assert!(std::rc::Rc::ptr_eq(&entry, &found));
    }

    #[test]
    fn self_cycle() {
        let head = shared_list(&[1]).unwrap();
        let entry = head.clone();
        let tail = head.clone();
        tail.borrow_mut().next = Some(entry.clone());
        let found = Solution::detect_cycle(Some(head)).unwrap();
        assert!(std::rc::Rc::ptr_eq(&entry, &found));
    }

    #[test]
    fn no_cycle() {
        assert!(Solution::detect_cycle(shared_list(&[1, 2])).is_none());
    }

    #[test]
    fn empty() {
        assert!(Solution::detect_cycle(None).is_none());
    }
}

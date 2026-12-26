// 141. Linked List Cycle — Easy
// https://leetcode.com/problems/linked-list-cycle/

#[path = "../support/shared_list.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn has_cycle(head: SharedList) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cycle_to_middle() {
        let head = shared_list(&[1, 2, 3]).unwrap();
        let entry = head.borrow().next.clone().unwrap();
        let tail = entry.borrow().next.clone().unwrap();
        tail.borrow_mut().next = Some(entry.clone());
        assert!(Solution::has_cycle(Some(head)));
    }

    #[test]
    fn self_cycle() {
        let head = shared_list(&[5]).unwrap();
        let entry = head.clone();
        let tail = head.clone();
        tail.borrow_mut().next = Some(entry.clone());
        assert!(Solution::has_cycle(Some(head)));
    }

    #[test]
    fn acyclic_and_empty() {
        assert!(!Solution::has_cycle(shared_list(&[1, 2])));
        assert!(!Solution::has_cycle(None));
    }
}

// 92. Reverse Linked List II — Medium
// https://leetcode.com/problems/reverse-linked-list-ii/

#[path = "../support/list.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn reverse_between(head: List, left: i32, right: i32) -> List {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn middle_segment() {
        assert_eq!(
            list(&[1, 4, 3, 2, 5]),
            Solution::reverse_between(list(&[1, 2, 3, 4, 5]), 2, 4)
        );
    }

    #[test]
    fn whole_list() {
        assert_eq!(
            list(&[3, 2, 1]),
            Solution::reverse_between(list(&[1, 2, 3]), 1, 3)
        );
    }

    #[test]
    fn singleton() {
        assert_eq!(list(&[5]), Solution::reverse_between(list(&[5]), 1, 1));
    }
}

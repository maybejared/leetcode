// 206. Reverse Linked List — Easy
// https://leetcode.com/problems/reverse-linked-list/

#[path = "../support/list.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn reverse_list(head: List) -> List {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(list(&[9, 2, 4]), Solution::reverse_list(list(&[4, 2, 9])));
    }

    #[test]
    fn case_2() {
        assert_eq!(list(&[7]), Solution::reverse_list(list(&[7])));
    }

    #[test]
    fn case_3() {
        assert_eq!(list(&[]), Solution::reverse_list(None));
    }
}

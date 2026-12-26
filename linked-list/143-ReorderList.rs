// 143. Reorder List — Medium
// https://leetcode.com/problems/reorder-list/

#[path = "../support/list.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn reorder_list(head: &mut List) {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn even_length() {
        let mut head = list(&[1, 2, 3, 4]);
        Solution::reorder_list(&mut head);
        assert_eq!(list(&[1, 4, 2, 3]), head);
    }

    #[test]
    fn odd_length() {
        let mut head = list(&[1, 2, 3, 4, 5]);
        Solution::reorder_list(&mut head);
        assert_eq!(list(&[1, 5, 2, 4, 3]), head);
    }

    #[test]
    fn singleton() {
        let mut head = list(&[8]);
        Solution::reorder_list(&mut head);
        assert_eq!(list(&[8]), head);
    }
}

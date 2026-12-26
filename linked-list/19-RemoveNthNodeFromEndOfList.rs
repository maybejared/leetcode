// 19. Remove Nth Node From End of List — Medium
// https://leetcode.com/problems/remove-nth-node-from-end-of-list/

#[path = "../support/list.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn remove_nth_from_end(head: List, n: i32) -> List {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            list(&[2, 4, 8]),
            Solution::remove_nth_from_end(list(&[2, 4, 6, 8]), 2)
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(list(&[2]), Solution::remove_nth_from_end(list(&[1, 2]), 2));
    }

    #[test]
    fn case_3() {
        assert_eq!(list(&[]), Solution::remove_nth_from_end(list(&[1]), 1));
    }
}

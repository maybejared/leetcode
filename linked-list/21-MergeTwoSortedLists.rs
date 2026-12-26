// 21. Merge Two Sorted Lists — Easy
// https://leetcode.com/problems/merge-two-sorted-lists/

#[path = "../support/list.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn merge_two_lists(list1: List, list2: List) -> List {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            list(&[1, 2, 3, 4]),
            Solution::merge_two_lists(list(&[1, 4]), list(&[2, 3]))
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(list(&[0]), Solution::merge_two_lists(None, list(&[0])));
    }

    #[test]
    fn case_3() {
        assert_eq!(
            list(&[2, 2]),
            Solution::merge_two_lists(list(&[2]), list(&[2]))
        );
    }
}

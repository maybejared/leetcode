// 23. Merge K Sorted Lists — Hard
// https://leetcode.com/problems/merge-k-sorted-lists/

#[path = "../support/list.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn merge_k_lists(lists: Vec<List>) -> List {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            list(&[1, 2, 3, 4, 5]),
            Solution::merge_k_lists(vec![list(&[1, 5]), list(&[2, 4]), list(&[3])])
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(list(&[]), Solution::merge_k_lists(Vec::<List>::new()));
    }

    #[test]
    fn case_3() {
        assert_eq!(
            list(&[2, 2]),
            Solution::merge_k_lists(vec![None, list(&[2, 2]), None])
        );
    }
}

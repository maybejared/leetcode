// 25. Reverse Nodes In K Group — Hard
// https://leetcode.com/problems/reverse-nodes-in-k-group/

#[path = "../support/list.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn reverse_k_group(head: List, k: i32) -> List {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            list(&[2, 1, 4, 3, 5]),
            Solution::reverse_k_group(list(&[1, 2, 3, 4, 5]), 2)
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(
            list(&[3, 2, 1, 4, 5]),
            Solution::reverse_k_group(list(&[1, 2, 3, 4, 5]), 3)
        );
    }

    #[test]
    fn case_3() {
        assert_eq!(list(&[7]), Solution::reverse_k_group(list(&[7]), 1));
    }
}

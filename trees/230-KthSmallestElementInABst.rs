// 230. Kth Smallest Element In a Bst — Medium
// https://leetcode.com/problems/kth-smallest-element-in-a-bst/

#[path = "../support/tree.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn kth_smallest(root: Tree, k: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            3,
            Solution::kth_smallest(tree(&[Some(5), Some(2), Some(8), Some(1), Some(3)]), 3)
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(
            1,
            Solution::kth_smallest(tree(&[Some(5), Some(2), Some(8), Some(1), Some(3)]), 1)
        );
    }

    #[test]
    fn case_3() {
        assert_eq!(7, Solution::kth_smallest(tree(&[Some(7)]), 1));
    }
}

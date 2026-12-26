// 437. Path Sum III — Medium
// https://leetcode.com/problems/path-sum-iii/

#[path = "../support/tree.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn path_sum(root: Tree, target_sum: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paths_can_start_below_root() {
        assert_eq!(
            3,
            Solution::path_sum(
                tree(&[
                    Some(10),
                    Some(5),
                    Some(-3),
                    Some(3),
                    Some(2),
                    None,
                    Some(11),
                    Some(3),
                    Some(-2),
                    None,
                    Some(1)
                ]),
                8
            )
        );
    }

    #[test]
    fn overlapping_zero_paths() {
        assert_eq!(5, Solution::path_sum(tree(&[Some(0), Some(0), Some(0)]), 0));
    }

    #[test]
    fn empty() {
        assert_eq!(0, Solution::path_sum(None, 0));
    }

    #[test]
    fn prefix_sums_exceed_int_range() {
        assert_eq!(
            0,
            Solution::path_sum(
                tree(&[
                    Some(1000000000),
                    Some(1000000000),
                    None,
                    Some(294967296),
                    None,
                    Some(1000000000),
                    None,
                    Some(1000000000),
                    None,
                    Some(1000000000)
                ]),
                0
            )
        );
    }
}

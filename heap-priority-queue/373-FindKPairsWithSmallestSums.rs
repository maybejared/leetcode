// 373. Find K Pairs with Smallest Sums — Medium
// https://leetcode.com/problems/find-k-pairs-with-smallest-sums/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn k_smallest_pairs(nums1: Vec<i32>, nums2: Vec<i32>, k: i32) -> Vec<Vec<i32>> {
        todo!()
    }
}

#[cfg(test)]
#[path = "../support/assertions.rs"]
mod fixtures;

#[cfg(test)]
mod tests {
    use super::*;
    use fixtures::*;
    #[test]
    fn three_smallest() {
        assert_unordered(
            vec![vec![1, 2], vec![1, 4], vec![1, 6]],
            Solution::k_smallest_pairs(vec![1, 7, 11], vec![2, 4, 6], 3),
        );
    }

    #[test]
    fn duplicate_pairs() {
        assert_unordered(
            vec![vec![1, 1], vec![1, 1]],
            Solution::k_smallest_pairs(vec![1, 1, 2], vec![1, 2, 3], 2),
        );
    }

    #[test]
    fn all_pairs_requested() {
        assert_unordered(
            vec![vec![1, 3], vec![2, 3]],
            Solution::k_smallest_pairs(vec![1, 2], vec![3], 2),
        );
    }
}

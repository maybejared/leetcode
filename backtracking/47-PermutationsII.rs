// 47. Permutations II — Medium
// https://leetcode.com/problems/permutations-ii/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn permute_unique(nums: Vec<i32>) -> Vec<Vec<i32>> {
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
    fn duplicate_input() {
        assert_unordered(
            vec![vec![1, 1, 2], vec![1, 2, 1], vec![2, 1, 1]],
            Solution::permute_unique(vec![1, 1, 2]),
        );
    }

    #[test]
    fn all_equal() {
        assert_unordered(vec![vec![2, 2]], Solution::permute_unique(vec![2, 2]));
    }

    #[test]
    fn distinct_input() {
        assert_unordered(
            vec![vec![1, 2], vec![2, 1]],
            Solution::permute_unique(vec![1, 2]),
        );
    }
}

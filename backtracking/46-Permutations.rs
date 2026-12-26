// 46. Permutations — Medium
// https://leetcode.com/problems/permutations/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn permute(nums: Vec<i32>) -> Vec<Vec<i32>> {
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
    fn case_1() {
        assert_unordered(vec![vec![1, 2], vec![2, 1]], Solution::permute(vec![1, 2]));
    }

    #[test]
    fn case_2() {
        assert_unordered(vec![vec![5]], Solution::permute(vec![5]));
    }

    #[test]
    fn case_3() {
        assert_unordered(
            vec![vec![-1, 0], vec![0, -1]],
            Solution::permute(vec![-1, 0]),
        );
    }
}

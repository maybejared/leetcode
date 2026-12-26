// 40. Combination Sum II — Medium
// https://leetcode.com/problems/combination-sum-ii/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn combination_sum2(candidates: Vec<i32>, target: i32) -> Vec<Vec<i32>> {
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
        assert_groups(
            vec![vec![1, 1, 2], vec![1, 3]],
            Solution::combination_sum2(vec![1, 1, 2, 3], 4),
        );
    }

    #[test]
    fn case_2() {
        assert_groups(
            vec![vec![2, 2]],
            Solution::combination_sum2(vec![2, 2, 2], 4),
        );
    }

    #[test]
    fn case_3() {
        assert_groups(
            Vec::<Vec<i32>>::new(),
            Solution::combination_sum2(vec![3], 6),
        );
    }
}

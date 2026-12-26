// 39. Combination Sum — Medium
// https://leetcode.com/problems/combination-sum/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn combination_sum(candidates: Vec<i32>, target: i32) -> Vec<Vec<i32>> {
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
            vec![vec![2, 2, 3], vec![2, 5]],
            Solution::combination_sum(vec![2, 3, 5], 7),
        );
    }

    #[test]
    fn case_2() {
        assert_groups(
            Vec::<Vec<i32>>::new(),
            Solution::combination_sum(vec![4, 6], 5),
        );
    }

    #[test]
    fn case_3() {
        assert_groups(vec![vec![3, 3, 3]], Solution::combination_sum(vec![3], 9));
    }
}

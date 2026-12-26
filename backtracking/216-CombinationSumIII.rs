// 216. Combination Sum III — Medium
// https://leetcode.com/problems/combination-sum-iii/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn combination_sum3(k: i32, n: i32) -> Vec<Vec<i32>> {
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
    fn one_combination() {
        assert_groups(vec![vec![1, 2, 4]], Solution::combination_sum3(3, 7));
    }

    #[test]
    fn multiple_combinations() {
        assert_groups(
            vec![vec![1, 2, 6], vec![1, 3, 5], vec![2, 3, 4]],
            Solution::combination_sum3(3, 9),
        );
    }

    #[test]
    fn impossible() {
        assert_groups(Vec::<Vec<i32>>::new(), Solution::combination_sum3(4, 1));
    }
}

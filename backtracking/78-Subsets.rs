// 78. Subsets — Medium
// https://leetcode.com/problems/subsets/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn subsets(nums: Vec<i32>) -> Vec<Vec<i32>> {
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
            vec![vec![], vec![2], vec![5], vec![2, 5]],
            Solution::subsets(vec![2, 5]),
        );
    }

    #[test]
    fn case_2() {
        assert_groups(vec![vec![], vec![0]], Solution::subsets(vec![0]));
    }

    #[test]
    fn case_3() {
        assert_groups(
            vec![vec![], vec![-1], vec![1], vec![-1, 1]],
            Solution::subsets(vec![-1, 1]),
        );
    }
}

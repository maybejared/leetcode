// 90. Subsets II — Medium
// https://leetcode.com/problems/subsets-ii/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn subsets_with_dup(nums: Vec<i32>) -> Vec<Vec<i32>> {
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
            vec![
                vec![],
                vec![1],
                vec![2],
                vec![1, 2],
                vec![2, 2],
                vec![1, 2, 2],
            ],
            Solution::subsets_with_dup(vec![1, 2, 2]),
        );
    }

    #[test]
    fn case_2() {
        assert_groups(
            vec![vec![], vec![0], vec![0, 0]],
            Solution::subsets_with_dup(vec![0, 0]),
        );
    }

    #[test]
    fn case_3() {
        assert_groups(vec![vec![], vec![4]], Solution::subsets_with_dup(vec![4]));
    }
}

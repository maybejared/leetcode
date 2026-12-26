// 15. 3Sum — Medium
// https://leetcode.com/problems/3sum/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn three_sum(nums: Vec<i32>) -> Vec<Vec<i32>> {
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
            vec![vec![-2, 0, 2], vec![-2, 1, 1]],
            Solution::three_sum(vec![-2, 0, 1, 1, 2]),
        );
    }

    #[test]
    fn case_2() {
        assert_groups(vec![vec![0, 0, 0]], Solution::three_sum(vec![0, 0, 0, 0]));
    }

    #[test]
    fn case_3() {
        assert_groups(Vec::<Vec<i32>>::new(), Solution::three_sum(vec![1, 2, 3]));
    }
}

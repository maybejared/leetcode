// 973. K Closest Points to Origin — Medium
// https://leetcode.com/problems/k-closest-points-to-origin/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn k_closest(points: Vec<Vec<i32>>, k: i32) -> Vec<Vec<i32>> {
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
        assert_unordered(
            vec![vec![1, 1], vec![-1, 0]],
            Solution::k_closest(vec![vec![1, 1], vec![3, 4], vec![-1, 0]], 2),
        );
    }

    #[test]
    fn case_2() {
        assert_unordered(vec![vec![0, 0]], Solution::k_closest(vec![vec![0, 0]], 1));
    }

    #[test]
    fn case_3() {
        assert_unordered(
            vec![vec![2, 0], vec![0, 2]],
            Solution::k_closest(vec![vec![2, 0], vec![0, 2]], 2),
        );
    }
}

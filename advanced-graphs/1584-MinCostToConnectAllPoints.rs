// 1584. Min Cost to Connect All Points — Medium
// https://leetcode.com/problems/min-cost-to-connect-all-points/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn min_cost_connect_points(points: Vec<Vec<i32>>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            5,
            Solution::min_cost_connect_points(vec![vec![0, 0], vec![2, 0], vec![2, 3]])
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(
            4,
            Solution::min_cost_connect_points(vec![vec![-1, -1], vec![1, 1]])
        );
    }

    #[test]
    fn case_3() {
        assert_eq!(0, Solution::min_cost_connect_points(vec![vec![7, 7]]));
    }
}

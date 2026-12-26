// 746. Min Cost Climbing Stairs — Easy
// https://leetcode.com/problems/min-cost-climbing-stairs/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn min_cost_climbing_stairs(cost: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(7, Solution::min_cost_climbing_stairs(vec![5, 9, 2]));
    }

    #[test]
    fn case_2() {
        assert_eq!(1, Solution::min_cost_climbing_stairs(vec![3, 1]));
    }

    #[test]
    fn case_3() {
        assert_eq!(0, Solution::min_cost_climbing_stairs(vec![0, 0, 0]));
    }
}

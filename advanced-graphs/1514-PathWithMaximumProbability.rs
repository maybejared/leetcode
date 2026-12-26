// 1514. Path with Maximum Probability — Medium
// https://leetcode.com/problems/path-with-maximum-probability/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn max_probability(
        n: i32,
        edges: Vec<Vec<i32>>,
        succ_prob: Vec<f64>,
        start_node: i32,
        end_node: i32,
    ) -> f64 {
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
    fn indirect_path_wins() {
        assert_near(
            0.25,
            Solution::max_probability(
                3,
                vec![vec![0, 1], vec![1, 2], vec![0, 2]],
                vec![0.5, 0.5, 0.2],
                0,
                2,
            ),
        );
    }

    #[test]
    fn direct_path_wins() {
        assert_near(
            0.3,
            Solution::max_probability(
                3,
                vec![vec![0, 1], vec![1, 2], vec![0, 2]],
                vec![0.5, 0.5, 0.3],
                0,
                2,
            ),
        );
    }

    #[test]
    fn unreachable() {
        assert_near(
            0.0,
            Solution::max_probability(3, vec![vec![0, 1]], vec![0.5], 0, 2),
        );
    }
}

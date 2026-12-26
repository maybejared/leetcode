// 994. Rotting Oranges — Medium
// https://leetcode.com/problems/rotting-oranges/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn oranges_rotting(grid: Vec<Vec<i32>>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            3,
            Solution::oranges_rotting(vec![vec![2, 1, 1], vec![0, 1, 1]])
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(-1, Solution::oranges_rotting(vec![vec![2, 0, 1]]));
    }

    #[test]
    fn case_3() {
        assert_eq!(0, Solution::oranges_rotting(vec![vec![0, 2]]));
    }
}

// 1091. Shortest Path in Binary Matrix — Medium
// https://leetcode.com/problems/shortest-path-in-binary-matrix/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn shortest_path_binary_matrix(grid: Vec<Vec<i32>>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn diagonal_path() {
        assert_eq!(
            2,
            Solution::shortest_path_binary_matrix(vec![vec![0, 1], vec![1, 0]])
        );
    }

    #[test]
    fn blocked_start() {
        assert_eq!(
            -1,
            Solution::shortest_path_binary_matrix(vec![vec![1, 0], vec![0, 0]])
        );
    }

    #[test]
    fn single_cell() {
        assert_eq!(1, Solution::shortest_path_binary_matrix(vec![vec![0]]));
    }

    #[test]
    fn blocked_destination() {
        assert_eq!(
            -1,
            Solution::shortest_path_binary_matrix(vec![vec![0, 0], vec![0, 1]])
        );
    }
}

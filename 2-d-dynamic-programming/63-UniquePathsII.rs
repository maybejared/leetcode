// 63. Unique Paths II — Medium
// https://leetcode.com/problems/unique-paths-ii/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn unique_paths_with_obstacles(obstacle_grid: Vec<Vec<i32>>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn central_obstacle() {
        assert_eq!(
            2,
            Solution::unique_paths_with_obstacles(vec![
                vec![0, 0, 0],
                vec![0, 1, 0],
                vec![0, 0, 0]
            ])
        );
    }

    #[test]
    fn blocked_start() {
        assert_eq!(0, Solution::unique_paths_with_obstacles(vec![vec![1]]));
    }

    #[test]
    fn single_open_cell() {
        assert_eq!(1, Solution::unique_paths_with_obstacles(vec![vec![0]]));
    }

    #[test]
    fn blocked_destination() {
        assert_eq!(
            0,
            Solution::unique_paths_with_obstacles(vec![vec![0, 0], vec![0, 1]])
        );
    }
}

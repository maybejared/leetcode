// 1971. Find if Path Exists in Graph — Easy
// https://leetcode.com/problems/find-if-path-exists-in-graph/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn valid_path(n: i32, edges: Vec<Vec<i32>>, source: i32, destination: i32) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn connected() {
        assert!(Solution::valid_path(
            3,
            vec![vec![0, 1], vec![1, 2], vec![2, 0]],
            0,
            2
        ));
    }

    #[test]
    fn disconnected() {
        assert!(!Solution::valid_path(4, vec![vec![0, 1], vec![2, 3]], 0, 3));
    }

    #[test]
    fn same_vertex() {
        assert!(Solution::valid_path(1, vec![], 0, 0));
    }
}

// 785. Is Graph Bipartite — Medium
// https://leetcode.com/problems/is-graph-bipartite/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn is_bipartite(graph: Vec<Vec<i32>>) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn even_cycle() {
        assert!(Solution::is_bipartite(vec![
            vec![1, 3],
            vec![0, 2],
            vec![1, 3],
            vec![0, 2]
        ]));
    }

    #[test]
    fn odd_cycle() {
        assert!(!Solution::is_bipartite(vec![
            vec![1, 2],
            vec![0, 2],
            vec![0, 1]
        ]));
    }

    #[test]
    fn disconnected_odd_cycle() {
        assert!(!Solution::is_bipartite(vec![
            vec![],
            vec![2, 3],
            vec![1, 3],
            vec![1, 2]
        ]));
    }

    #[test]
    fn isolated_vertex() {
        assert!(Solution::is_bipartite(vec![vec![]]));
    }
}

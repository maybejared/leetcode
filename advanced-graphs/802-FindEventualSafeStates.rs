// 802. Find Eventual Safe States — Medium
// https://leetcode.com/problems/find-eventual-safe-states/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn eventual_safe_nodes(graph: Vec<Vec<i32>>) -> Vec<i32> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cycle_and_safe_branches() {
        assert_eq!(
            vec![2, 4, 5, 6],
            Solution::eventual_safe_nodes(vec![
                vec![1, 2],
                vec![2, 3],
                vec![5],
                vec![0],
                vec![5],
                vec![],
                vec![]
            ])
        );
    }

    #[test]
    fn self_cycle() {
        assert_eq!(
            Vec::<i32>::new(),
            Solution::eventual_safe_nodes(vec![vec![0]])
        );
    }

    #[test]
    fn all_terminal() {
        assert_eq!(
            vec![0, 1],
            Solution::eventual_safe_nodes(vec![vec![], vec![]])
        );
    }
}

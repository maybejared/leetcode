// 323. Number of Connected Components In An Undirected Graph — Medium
// https://leetcode.com/problems/number-of-connected-components-in-an-undirected-graph/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn count_components(n: i32, edges: Vec<Vec<i32>>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            2,
            Solution::count_components(5, vec![vec![0, 1], vec![1, 2], vec![3, 4]])
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(3, Solution::count_components(3, Vec::<Vec<i32>>::new()));
    }

    #[test]
    fn case_3() {
        assert_eq!(
            1,
            Solution::count_components(3, vec![vec![0, 1], vec![1, 2], vec![0, 2]])
        );
    }
}

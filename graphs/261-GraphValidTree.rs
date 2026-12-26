// 261. Graph Valid Tree — Medium
// https://leetcode.com/problems/graph-valid-tree/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn valid_tree(n: i32, edges: Vec<Vec<i32>>) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert!(Solution::valid_tree(
            4,
            vec![vec![0, 1], vec![1, 2], vec![1, 3]]
        ));
    }

    #[test]
    fn case_2() {
        assert!(!Solution::valid_tree(
            4,
            vec![vec![0, 1], vec![1, 2], vec![2, 0]]
        ));
    }

    #[test]
    fn case_3() {
        assert!(Solution::valid_tree(1, Vec::<Vec<i32>>::new()));
    }

    #[test]
    fn case_4() {
        assert!(!Solution::valid_tree(3, vec![vec![0, 1]]));
    }
}

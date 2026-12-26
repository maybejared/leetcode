// 684. Redundant Connection — Medium
// https://leetcode.com/problems/redundant-connection/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn find_redundant_connection(edges: Vec<Vec<i32>>) -> Vec<i32> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            vec![1, 3],
            Solution::find_redundant_connection(vec![vec![1, 2], vec![2, 3], vec![1, 3]])
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(
            vec![1, 4],
            Solution::find_redundant_connection(vec![
                vec![1, 2],
                vec![2, 3],
                vec![3, 4],
                vec![1, 4]
            ])
        );
    }

    #[test]
    fn case_3() {
        assert_eq!(
            vec![2, 3],
            Solution::find_redundant_connection(vec![vec![1, 3], vec![1, 2], vec![2, 3]])
        );
    }
}

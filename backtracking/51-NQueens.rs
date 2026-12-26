// 51. N Queens — Hard
// https://leetcode.com/problems/n-queens/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn solve_n_queens(n: i32) -> Vec<Vec<String>> {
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
    fn case_1() {
        assert_unordered(vec![vec!["Q".to_string()]], Solution::solve_n_queens(1));
    }

    #[test]
    fn case_2() {
        assert_unordered(Vec::<Vec<String>>::new(), Solution::solve_n_queens(3));
    }

    #[test]
    fn case_3() {
        assert_unordered(
            vec![
                vec![
                    ".Q..".to_string(),
                    "...Q".to_string(),
                    "Q...".to_string(),
                    "..Q.".to_string(),
                ],
                vec![
                    "..Q.".to_string(),
                    "Q...".to_string(),
                    "...Q".to_string(),
                    ".Q..".to_string(),
                ],
            ],
            Solution::solve_n_queens(4),
        );
    }
}

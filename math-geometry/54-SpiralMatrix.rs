// 54. Spiral Matrix — Medium
// https://leetcode.com/problems/spiral-matrix/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn spiral_order(matrix: Vec<Vec<i32>>) -> Vec<i32> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            vec![1, 2, 3, 6, 5, 4],
            Solution::spiral_order(vec![vec![1, 2, 3], vec![4, 5, 6]])
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(vec![1, 2, 3], Solution::spiral_order(vec![vec![1, 2, 3]]));
    }

    #[test]
    fn case_3() {
        assert_eq!(
            vec![1, 2, 3],
            Solution::spiral_order(vec![vec![1], vec![2], vec![3]])
        );
    }
}

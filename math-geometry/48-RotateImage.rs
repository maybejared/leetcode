// 48. Rotate Image — Medium
// https://leetcode.com/problems/rotate-image/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn rotate(matrix: &mut [Vec<i32>]) {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_by_two() {
        let mut m = vec![vec![1, 2], vec![3, 4]];
        Solution::rotate(&mut m);
        assert_eq!(vec![vec![3, 1], vec![4, 2]], m);
    }

    #[test]
    fn three_by_three() {
        let mut m = vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]];
        Solution::rotate(&mut m);
        assert_eq!(vec![vec![7, 4, 1], vec![8, 5, 2], vec![9, 6, 3]], m);
    }

    #[test]
    fn singleton() {
        let mut m = vec![vec![5]];
        Solution::rotate(&mut m);
        assert_eq!(vec![vec![5]], m);
    }
}

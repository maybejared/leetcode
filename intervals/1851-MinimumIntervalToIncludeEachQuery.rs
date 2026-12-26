// 1851. Minimum Interval to Include Each Query — Hard
// https://leetcode.com/problems/minimum-interval-to-include-each-query/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn min_interval(intervals: Vec<Vec<i32>>, queries: Vec<i32>) -> Vec<i32> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            vec![1, 4, -1],
            Solution::min_interval(vec![vec![1, 4], vec![2, 2], vec![5, 8]], vec![2, 4, 9])
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(
            vec![1, 1],
            Solution::min_interval(vec![vec![3, 3]], vec![3, 3])
        );
    }

    #[test]
    fn case_3() {
        assert_eq!(
            vec![3, 10, 3],
            Solution::min_interval(vec![vec![1, 10], vec![2, 4]], vec![4, 1, 2])
        );
    }
}

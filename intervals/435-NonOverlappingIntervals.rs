// 435. Non Overlapping Intervals — Medium
// https://leetcode.com/problems/non-overlapping-intervals/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn erase_overlap_intervals(intervals: Vec<Vec<i32>>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            1,
            Solution::erase_overlap_intervals(vec![vec![1, 3], vec![2, 4], vec![3, 5]])
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(
            0,
            Solution::erase_overlap_intervals(vec![vec![1, 2], vec![2, 3]])
        );
    }

    #[test]
    fn case_3() {
        assert_eq!(
            2,
            Solution::erase_overlap_intervals(vec![vec![1, 2], vec![1, 2], vec![1, 2]])
        );
    }
}

// 452. Minimum Number of Arrows to Burst Balloons — Medium
// https://leetcode.com/problems/minimum-number-of-arrows-to-burst-balloons/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn find_min_arrow_shots(points: Vec<Vec<i32>>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overlapping_groups() {
        assert_eq!(
            2,
            Solution::find_min_arrow_shots(vec![vec![10, 16], vec![2, 8], vec![1, 6], vec![7, 12]])
        );
    }

    #[test]
    fn touching_endpoints() {
        assert_eq!(
            1,
            Solution::find_min_arrow_shots(vec![vec![1, 2], vec![2, 3]])
        );
    }

    #[test]
    fn disjoint() {
        assert_eq!(
            3,
            Solution::find_min_arrow_shots(vec![vec![1, 2], vec![3, 4], vec![5, 6]])
        );
    }
}

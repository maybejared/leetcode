// 695. Max Area of Island — Medium
// https://leetcode.com/problems/max-area-of-island/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn max_area_of_island(grid: Vec<Vec<i32>>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            3,
            Solution::max_area_of_island(vec![vec![1, 1, 0], vec![0, 1, 0], vec![1, 0, 1]])
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(0, Solution::max_area_of_island(vec![vec![0, 0]]));
    }

    #[test]
    fn case_3() {
        assert_eq!(1, Solution::max_area_of_island(vec![vec![1]]));
    }
}

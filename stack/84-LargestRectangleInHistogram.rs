// 84. Largest Rectangle In Histogram — Hard
// https://leetcode.com/problems/largest-rectangle-in-histogram/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn largest_rectangle_area(heights: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(6, Solution::largest_rectangle_area(vec![3, 1, 3, 3]));
    }

    #[test]
    fn case_2() {
        assert_eq!(6, Solution::largest_rectangle_area(vec![2, 2, 2]));
    }

    #[test]
    fn case_3() {
        assert_eq!(0, Solution::largest_rectangle_area(vec![0]));
    }
}

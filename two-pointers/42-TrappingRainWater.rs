// 42. Trapping Rain Water — Hard
// https://leetcode.com/problems/trapping-rain-water/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn trap(height: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(7, Solution::trap(vec![3, 0, 2, 0, 4]));
    }

    #[test]
    fn case_2() {
        assert_eq!(0, Solution::trap(vec![1, 2, 3, 4]));
    }

    #[test]
    fn case_3() {
        assert_eq!(2, Solution::trap(vec![2, 0, 2]));
    }
}

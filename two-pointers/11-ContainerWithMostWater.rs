// 11. Container With Most Water — Medium
// https://leetcode.com/problems/container-with-most-water/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn max_area(height: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(12, Solution::max_area(vec![3, 1, 2, 4, 5]));
    }

    #[test]
    fn case_2() {
        assert_eq!(2, Solution::max_area(vec![2, 2]));
    }

    #[test]
    fn case_3() {
        assert_eq!(3, Solution::max_area(vec![1, 1, 1, 1]));
    }
}

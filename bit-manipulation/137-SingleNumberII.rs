// 137. Single Number II — Medium
// https://leetcode.com/problems/single-number-ii/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn single_number(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn triplicate_values() {
        assert_eq!(3, Solution::single_number(vec![2, 2, 3, 2]));
    }

    #[test]
    fn multiple_groups() {
        assert_eq!(99, Solution::single_number(vec![0, 1, 0, 1, 0, 1, 99]));
    }

    #[test]
    fn negative_unique_value() {
        assert_eq!(-7, Solution::single_number(vec![-2, -2, -2, -7]));
    }
}

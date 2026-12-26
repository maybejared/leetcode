// 136. Single Number — Easy
// https://leetcode.com/problems/single-number/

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
    fn case_1() {
        assert_eq!(2, Solution::single_number(vec![4, 2, 4, 3, 3]));
    }

    #[test]
    fn case_2() {
        assert_eq!(7, Solution::single_number(vec![-1, 7, -1]));
    }

    #[test]
    fn case_3() {
        assert_eq!(0, Solution::single_number(vec![0]));
    }
}

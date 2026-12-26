// 268. Missing Number — Easy
// https://leetcode.com/problems/missing-number/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn missing_number(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(2, Solution::missing_number(vec![4, 0, 1, 3]));
    }

    #[test]
    fn case_2() {
        assert_eq!(0, Solution::missing_number(vec![1]));
    }

    #[test]
    fn case_3() {
        assert_eq!(2, Solution::missing_number(vec![0, 1]));
    }
}

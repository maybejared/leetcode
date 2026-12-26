// 152. Maximum Product Subarray — Medium
// https://leetcode.com/problems/maximum-product-subarray/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn max_product(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(24, Solution::max_product(vec![-2, 3, -4]));
    }

    #[test]
    fn case_2() {
        assert_eq!(0, Solution::max_product(vec![-2, 0, -1]));
    }

    #[test]
    fn case_3() {
        assert_eq!(-3, Solution::max_product(vec![-3]));
    }
}

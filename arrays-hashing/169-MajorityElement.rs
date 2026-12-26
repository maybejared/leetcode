// 169. Majority Element — Easy
// https://leetcode.com/problems/majority-element/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn majority_element(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn majority_at_end() {
        assert_eq!(3, Solution::majority_element(vec![3, 2, 3]));
    }

    #[test]
    fn mixed_values() {
        assert_eq!(2, Solution::majority_element(vec![2, 2, 1, 1, 1, 2, 2]));
    }

    #[test]
    fn singleton() {
        assert_eq!(-1, Solution::majority_element(vec![-1]));
    }
}

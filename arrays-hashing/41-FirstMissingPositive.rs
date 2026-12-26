// 41. First Missing Positive — Hard
// https://leetcode.com/problems/first-missing-positive/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn first_missing_positive(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contains_zero() {
        assert_eq!(3, Solution::first_missing_positive(vec![1, 2, 0]));
    }

    #[test]
    fn negative_values() {
        assert_eq!(2, Solution::first_missing_positive(vec![3, 4, -1, 1]));
    }

    #[test]
    fn missing_one() {
        assert_eq!(1, Solution::first_missing_positive(vec![7, 8, 9, 11, 12]));
    }

    #[test]
    fn duplicates() {
        assert_eq!(2, Solution::first_missing_positive(vec![1, 1]));
    }
}

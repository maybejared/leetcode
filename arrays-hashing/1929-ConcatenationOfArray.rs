// 1929. Concatenation of Array — Easy
// https://leetcode.com/problems/concatenation-of-array/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn get_concatenation(nums: Vec<i32>) -> Vec<i32> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repeated_values() {
        assert_eq!(
            vec![1, 2, 1, 1, 2, 1],
            Solution::get_concatenation(vec![1, 2, 1])
        );
    }

    #[test]
    fn singleton() {
        assert_eq!(vec![7, 7], Solution::get_concatenation(vec![7]));
    }
}

// 167. Two Sum II Input Array Is Sorted — Medium
// https://leetcode.com/problems/two-sum-ii-input-array-is-sorted/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn two_sum(numbers: Vec<i32>, target: i32) -> Vec<i32> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(vec![1, 4], Solution::two_sum(vec![1, 4, 6, 9], 10));
    }

    #[test]
    fn case_2() {
        assert_eq!(vec![1, 2], Solution::two_sum(vec![2, 2], 4));
    }

    #[test]
    fn case_3() {
        assert_eq!(vec![1, 3], Solution::two_sum(vec![-5, -1, 3], -2));
    }
}

// 128. Longest Consecutive Sequence — Medium
// https://leetcode.com/problems/longest-consecutive-sequence/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(3, Solution::longest_consecutive(vec![9, 4, 6, 5, 20]));
    }

    #[test]
    fn case_2() {
        assert_eq!(3, Solution::longest_consecutive(vec![2, 2, 1, 3]));
    }

    #[test]
    fn case_3() {
        assert_eq!(0, Solution::longest_consecutive(vec![]));
    }

    #[test]
    fn case_4() {
        assert_eq!(3, Solution::longest_consecutive(vec![-2, -1, 0, 5]));
    }
}

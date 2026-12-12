// 1004. Max Consecutive Ones III — Medium
// https://leetcode.com/problems/max-consecutive-ones-iii/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn longest_ones(nums: Vec<i32>, k: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_flips() {
        assert_eq!(
            6,
            Solution::longest_ones(vec![1, 1, 1, 0, 0, 0, 1, 1, 1, 1, 0], 2)
        );
    }

    #[test]
    fn no_flips() {
        assert_eq!(3, Solution::longest_ones(vec![0, 1, 1, 1, 0], 0));
    }

    #[test]
    fn flip_all() {
        assert_eq!(3, Solution::longest_ones(vec![0, 0, 0], 3));
    }
}

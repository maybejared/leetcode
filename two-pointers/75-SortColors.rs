// 75. Sort Colors — Medium
// https://leetcode.com/problems/sort-colors/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn sort_colors(nums: &mut [i32]) {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mixed_colors() {
        let mut nums = vec![2, 0, 2, 1, 1, 0];
        Solution::sort_colors(&mut nums);
        assert_eq!(vec![0, 0, 1, 1, 2, 2], nums);
    }

    #[test]
    fn two_colors() {
        let mut nums = vec![2, 0, 1];
        Solution::sort_colors(&mut nums);
        assert_eq!(vec![0, 1, 2], nums);
    }

    #[test]
    fn single_color() {
        let mut nums = vec![1];
        Solution::sort_colors(&mut nums);
        assert_eq!(vec![1], nums);
    }
}

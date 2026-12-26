// 283. Move Zeroes — Easy
// https://leetcode.com/problems/move-zeroes/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn move_zeroes(nums: &mut [i32]) {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable_movement() {
        let mut nums = vec![0, 1, 0, 3, 12];
        Solution::move_zeroes(&mut nums);
        assert_eq!(vec![1, 3, 12, 0, 0], nums);
    }

    #[test]
    fn all_zeros() {
        let mut nums = vec![0, 0];
        Solution::move_zeroes(&mut nums);
        assert_eq!(vec![0, 0], nums);
    }

    #[test]
    fn no_zeros() {
        let mut nums = vec![1, 2];
        Solution::move_zeroes(&mut nums);
        assert_eq!(vec![1, 2], nums);
    }
}

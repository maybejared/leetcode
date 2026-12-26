// 189. Rotate Array — Medium
// https://leetcode.com/problems/rotate-array/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn rotate(nums: &mut [i32], k: i32) {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rotate_right() {
        let mut nums = vec![1, 2, 3, 4, 5, 6, 7];
        Solution::rotate(&mut nums, 3);
        assert_eq!(vec![5, 6, 7, 1, 2, 3, 4], nums);
    }

    #[test]
    fn k_exceeds_length() {
        let mut nums = vec![1, 2, 3];
        Solution::rotate(&mut nums, 4);
        assert_eq!(vec![3, 1, 2], nums);
    }

    #[test]
    fn zero_rotation() {
        let mut nums = vec![1, 2];
        Solution::rotate(&mut nums, 0);
        assert_eq!(vec![1, 2], nums);
    }
}

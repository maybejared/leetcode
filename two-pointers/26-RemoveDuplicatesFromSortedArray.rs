// 26. Remove Duplicates from Sorted Array — Easy
// https://leetcode.com/problems/remove-duplicates-from-sorted-array/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn remove_duplicates(nums: &mut [i32]) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repeated_values() {
        let mut nums = vec![0, 0, 1, 1, 1, 2, 2, 3, 3, 4];
        let k = Solution::remove_duplicates(&mut nums);
        assert_eq!(5, k);
        assert_eq!(vec![0, 1, 2, 3, 4], nums[..k as usize]);
    }

    #[test]
    fn all_equal() {
        let mut nums = vec![2, 2, 2];
        let k = Solution::remove_duplicates(&mut nums);
        assert_eq!(1, k);
        assert_eq!(vec![2], nums[..k as usize]);
    }
}

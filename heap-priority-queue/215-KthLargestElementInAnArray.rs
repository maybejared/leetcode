// 215. Kth Largest Element In An Array — Medium
// https://leetcode.com/problems/kth-largest-element-in-an-array/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn find_kth_largest(nums: Vec<i32>, k: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(5, Solution::find_kth_largest(vec![5, 1, 8, 3], 2));
    }

    #[test]
    fn case_2() {
        assert_eq!(2, Solution::find_kth_largest(vec![2, 2, 1], 2));
    }

    #[test]
    fn case_3() {
        assert_eq!(-7, Solution::find_kth_largest(vec![-7], 1));
    }
}

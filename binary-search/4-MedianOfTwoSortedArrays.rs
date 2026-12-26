// 4. Median of Two Sorted Arrays — Hard
// https://leetcode.com/problems/median-of-two-sorted-arrays/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn find_median_sorted_arrays(nums1: Vec<i32>, nums2: Vec<i32>) -> f64 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            3.0,
            Solution::find_median_sorted_arrays(vec![1, 5], vec![2, 3, 8])
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(
            3.0,
            Solution::find_median_sorted_arrays(vec![1, 4], vec![2, 7])
        );
    }

    #[test]
    fn case_3() {
        assert_eq!(6.0, Solution::find_median_sorted_arrays(vec![], vec![6]));
    }
}

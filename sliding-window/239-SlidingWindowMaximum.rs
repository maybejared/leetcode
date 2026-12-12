// 239. Sliding Window Maximum — Hard
// https://leetcode.com/problems/sliding-window-maximum/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn max_sliding_window(nums: Vec<i32>, k: i32) -> Vec<i32> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            vec![4, 5, 5],
            Solution::max_sliding_window(vec![4, 1, 3, 5, 2], 3)
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(vec![-2, -1], Solution::max_sliding_window(vec![-2, -1], 1));
    }

    #[test]
    fn case_3() {
        assert_eq!(vec![2], Solution::max_sliding_window(vec![2, 2, 2], 3));
    }
}

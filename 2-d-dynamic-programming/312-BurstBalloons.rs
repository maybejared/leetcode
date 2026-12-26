// 312. Burst Balloons — Hard
// https://leetcode.com/problems/burst-balloons/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn max_coins(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(9, Solution::max_coins(vec![2, 3]));
    }

    #[test]
    fn case_2() {
        assert_eq!(4, Solution::max_coins(vec![4]));
    }

    #[test]
    fn case_3() {
        assert_eq!(2, Solution::max_coins(vec![0, 2]));
    }
}

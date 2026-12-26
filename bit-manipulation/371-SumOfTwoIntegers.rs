// 371. Sum of Two Integers — Medium
// https://leetcode.com/problems/sum-of-two-integers/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn get_sum(a: i32, b: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(12, Solution::get_sum(7, 5));
    }

    #[test]
    fn case_2() {
        assert_eq!(-2, Solution::get_sum(-5, 3));
    }

    #[test]
    fn case_3() {
        assert_eq!(-10, Solution::get_sum(-4, -6));
    }

    #[test]
    fn case_4() {
        assert_eq!(0, Solution::get_sum(0, 0));
    }
}

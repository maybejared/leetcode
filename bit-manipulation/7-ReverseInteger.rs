// 7. Reverse Integer — Medium
// https://leetcode.com/problems/reverse-integer/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn reverse(x: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(21, Solution::reverse(120));
    }

    #[test]
    fn case_2() {
        assert_eq!(-654, Solution::reverse(-456));
    }

    #[test]
    fn case_3() {
        assert_eq!(0, Solution::reverse(1534236469));
    }

    #[test]
    fn case_4() {
        assert_eq!(0, Solution::reverse(i32::MIN));
    }
}

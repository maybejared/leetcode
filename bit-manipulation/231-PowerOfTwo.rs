// 231. Power of Two — Easy
// https://leetcode.com/problems/power-of-two/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn is_power_of_two(n: i32) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn powers() {
        assert!(Solution::is_power_of_two(1));
        assert!(Solution::is_power_of_two(16));
    }

    #[test]
    fn non_power() {
        assert!(!Solution::is_power_of_two(3));
    }

    #[test]
    fn zero_and_negatives() {
        assert!(!Solution::is_power_of_two(0));
        assert!(!Solution::is_power_of_two(i32::MIN));
    }
}

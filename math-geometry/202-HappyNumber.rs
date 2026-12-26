// 202. Happy Number — Easy
// https://leetcode.com/problems/happy-number/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn is_happy(n: i32) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert!(Solution::is_happy(7));
    }

    #[test]
    fn case_2() {
        assert!(!Solution::is_happy(2));
    }

    #[test]
    fn case_3() {
        assert!(Solution::is_happy(1));
    }
}

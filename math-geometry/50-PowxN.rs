// 50. Pow(x, n) — Medium
// https://leetcode.com/problems/powx-n/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn my_pow(x: f64, n: i32) -> f64 {
        todo!()
    }
}

#[cfg(test)]
#[path = "../support/assertions.rs"]
mod fixtures;

#[cfg(test)]
mod tests {
    use super::*;
    use fixtures::*;
    #[test]
    fn case_1() {
        assert_near(32.0, Solution::my_pow(2.0, 5));
    }

    #[test]
    fn case_2() {
        assert_near(0.125, Solution::my_pow(2.0, -3));
    }

    #[test]
    fn case_3() {
        assert_near(1.0, Solution::my_pow(3.0, 0));
    }

    #[test]
    fn case_4() {
        assert_near(1.0, Solution::my_pow(1.0, i32::MIN));
    }
}

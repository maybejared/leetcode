// 43. Multiply Strings — Medium
// https://leetcode.com/problems/multiply-strings/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn multiply(num1: String, num2: String) -> String {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            "156".to_string(),
            Solution::multiply("12".to_string(), "13".to_string())
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(
            "0".to_string(),
            Solution::multiply("0".to_string(), "999".to_string())
        );
    }

    #[test]
    fn case_3() {
        assert_eq!(
            "9801".to_string(),
            Solution::multiply("99".to_string(), "99".to_string())
        );
    }
}

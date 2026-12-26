// 739. Daily Temperatures — Medium
// https://leetcode.com/problems/daily-temperatures/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn daily_temperatures(temperatures: Vec<i32>) -> Vec<i32> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            vec![1, 2, 1, 0],
            Solution::daily_temperatures(vec![60, 62, 61, 65])
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(
            vec![0, 0, 0],
            Solution::daily_temperatures(vec![70, 70, 70])
        );
    }

    #[test]
    fn case_3() {
        assert_eq!(
            vec![0, 0, 0],
            Solution::daily_temperatures(vec![80, 75, 60])
        );
    }
}

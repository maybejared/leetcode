// 62. Unique Paths — Medium
// https://leetcode.com/problems/unique-paths/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn unique_paths(m: i32, n: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(10, Solution::unique_paths(3, 4));
    }

    #[test]
    fn case_2() {
        assert_eq!(1, Solution::unique_paths(1, 5));
    }

    #[test]
    fn case_3() {
        assert_eq!(2, Solution::unique_paths(2, 2));
    }
}

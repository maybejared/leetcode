// 200. Number of Islands — Medium
// https://leetcode.com/problems/number-of-islands/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn num_islands(grid: Vec<Vec<char>>) -> i32 {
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
        assert_eq!(2, Solution::num_islands(chars(&["110", "010", "001"])));
    }

    #[test]
    fn case_2() {
        assert_eq!(0, Solution::num_islands(chars(&["000", "000"])));
    }

    #[test]
    fn case_3() {
        assert_eq!(1, Solution::num_islands(chars(&["1"])));
    }
}

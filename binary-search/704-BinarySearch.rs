// 704. Binary Search — Easy
// https://leetcode.com/problems/binary-search/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn search(nums: Vec<i32>, target: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(2, Solution::search(vec![-4, 0, 3, 8], 3));
    }

    #[test]
    fn case_2() {
        assert_eq!(-1, Solution::search(vec![-4, 0, 3, 8], 5));
    }

    #[test]
    fn case_3() {
        assert_eq!(0, Solution::search(vec![2], 2));
    }
}

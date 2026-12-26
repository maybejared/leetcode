// 287. Find The Duplicate Number — Medium
// https://leetcode.com/problems/find-the-duplicate-number/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn find_duplicate(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(2, Solution::find_duplicate(vec![2, 1, 3, 4, 2]));
    }

    #[test]
    fn case_2() {
        assert_eq!(1, Solution::find_duplicate(vec![1, 1]));
    }

    #[test]
    fn case_3() {
        assert_eq!(3, Solution::find_duplicate(vec![3, 3, 3, 3]));
    }
}

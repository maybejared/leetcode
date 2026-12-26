// 35. Search Insert Position — Easy
// https://leetcode.com/problems/search-insert-position/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn search_insert(nums: Vec<i32>, target: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn found() {
        assert_eq!(2, Solution::search_insert(vec![1, 3, 5, 6], 5));
    }

    #[test]
    fn between() {
        assert_eq!(1, Solution::search_insert(vec![1, 3, 5, 6], 2));
    }

    #[test]
    fn after_end() {
        assert_eq!(4, Solution::search_insert(vec![1, 3, 5, 6], 7));
    }

    #[test]
    fn before_start() {
        assert_eq!(0, Solution::search_insert(vec![1], 0));
    }
}

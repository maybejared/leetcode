// 455. Assign Cookies — Easy
// https://leetcode.com/problems/assign-cookies/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn find_content_children(g: Vec<i32>, s: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn insufficient_cookies() {
        assert_eq!(
            1,
            Solution::find_content_children(vec![1, 2, 3], vec![1, 1])
        );
    }

    #[test]
    fn enough_cookies() {
        assert_eq!(
            2,
            Solution::find_content_children(vec![1, 2], vec![1, 2, 3])
        );
    }

    #[test]
    fn empty_cookies() {
        assert_eq!(0, Solution::find_content_children(vec![1], vec![]));
    }
}

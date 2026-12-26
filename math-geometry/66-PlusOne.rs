// 66. Plus One — Easy
// https://leetcode.com/problems/plus-one/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn plus_one(digits: Vec<i32>) -> Vec<i32> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(vec![1, 3, 0], Solution::plus_one(vec![1, 2, 9]));
    }

    #[test]
    fn case_2() {
        assert_eq!(vec![1, 0, 0], Solution::plus_one(vec![9, 9]));
    }

    #[test]
    fn case_3() {
        assert_eq!(vec![1], Solution::plus_one(vec![0]));
    }
}

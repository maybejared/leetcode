// 338. Counting Bits — Easy
// https://leetcode.com/problems/counting-bits/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn count_bits(n: i32) -> Vec<i32> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(vec![0, 1, 1, 2, 1], Solution::count_bits(4));
    }

    #[test]
    fn case_2() {
        assert_eq!(vec![0], Solution::count_bits(0));
    }

    #[test]
    fn case_3() {
        assert_eq!(vec![0, 1], Solution::count_bits(1));
    }
}

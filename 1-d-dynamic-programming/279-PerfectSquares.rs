// 279. Perfect Squares — Medium
// https://leetcode.com/problems/perfect-squares/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn num_squares(n: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn three_squares() {
        assert_eq!(3, Solution::num_squares(12));
    }

    #[test]
    fn two_squares() {
        assert_eq!(2, Solution::num_squares(13));
    }

    #[test]
    fn perfect_square() {
        assert_eq!(1, Solution::num_squares(16));
    }

    #[test]
    fn four_squares() {
        assert_eq!(4, Solution::num_squares(7));
    }
}

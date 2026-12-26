// 518. Coin Change II — Medium
// https://leetcode.com/problems/coin-change-ii/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn change(amount: i32, coins: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(4, Solution::change(6, vec![1, 3, 4]));
    }

    #[test]
    fn case_2() {
        assert_eq!(0, Solution::change(5, vec![2, 4]));
    }

    #[test]
    fn case_3() {
        assert_eq!(1, Solution::change(0, vec![2]));
    }
}

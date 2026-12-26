// 322. Coin Change — Medium
// https://leetcode.com/problems/coin-change/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn coin_change(coins: Vec<i32>, amount: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(2, Solution::coin_change(vec![1, 3, 4], 6));
    }

    #[test]
    fn case_2() {
        assert_eq!(-1, Solution::coin_change(vec![4, 6], 5));
    }

    #[test]
    fn case_3() {
        assert_eq!(0, Solution::coin_change(vec![2], 0));
    }
}

// 309. Best Time to Buy And Sell Stock With Cooldown — Medium
// https://leetcode.com/problems/best-time-to-buy-and-sell-stock-with-cooldown/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn max_profit(prices: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(3, Solution::max_profit(vec![1, 2, 3, 0, 2]));
    }

    #[test]
    fn case_2() {
        assert_eq!(0, Solution::max_profit(vec![4, 3, 2]));
    }

    #[test]
    fn case_3() {
        assert_eq!(3, Solution::max_profit(vec![1, 4]));
    }
}

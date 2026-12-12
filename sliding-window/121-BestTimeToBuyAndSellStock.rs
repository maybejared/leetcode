// 121. Best Time to Buy And Sell Stock — Easy
// https://leetcode.com/problems/best-time-to-buy-and-sell-stock/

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
        assert_eq!(6, Solution::max_profit(vec![8, 3, 6, 1, 7]));
    }

    #[test]
    fn case_2() {
        assert_eq!(0, Solution::max_profit(vec![5, 4, 2]));
    }

    #[test]
    fn case_3() {
        assert_eq!(0, Solution::max_profit(vec![3]));
    }
}

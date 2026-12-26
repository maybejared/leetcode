// 846. Hand of Straights — Medium
// https://leetcode.com/problems/hand-of-straights/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn is_n_straight_hand(hand: Vec<i32>, group_size: i32) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert!(Solution::is_n_straight_hand(vec![1, 2, 2, 3, 3, 4], 3));
    }

    #[test]
    fn case_2() {
        assert!(!Solution::is_n_straight_hand(vec![1, 2, 3, 5, 6, 8], 3));
    }

    #[test]
    fn case_3() {
        assert!(Solution::is_n_straight_hand(vec![9, 9], 1));
    }
}

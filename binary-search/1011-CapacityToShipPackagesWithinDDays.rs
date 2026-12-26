// 1011. Capacity To Ship Packages Within D Days — Medium
// https://leetcode.com/problems/capacity-to-ship-packages-within-d-days/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn ship_within_days(weights: Vec<i32>, days: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn five_days() {
        assert_eq!(
            15,
            Solution::ship_within_days(vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10], 5)
        );
    }

    #[test]
    fn three_days() {
        assert_eq!(6, Solution::ship_within_days(vec![3, 2, 2, 4, 1, 4], 3));
    }

    #[test]
    fn one_day() {
        assert_eq!(6, Solution::ship_within_days(vec![1, 2, 3], 1));
    }
}

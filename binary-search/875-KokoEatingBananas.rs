// 875. Koko Eating Bananas — Medium
// https://leetcode.com/problems/koko-eating-bananas/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn min_eating_speed(piles: Vec<i32>, h: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(4, Solution::min_eating_speed(vec![4, 8, 12], 6));
    }

    #[test]
    fn case_2() {
        assert_eq!(9, Solution::min_eating_speed(vec![9, 5], 2));
    }

    #[test]
    fn case_3() {
        assert_eq!(
            4,
            Solution::min_eating_speed(
                vec![1_000_000_000, 1_000_000_000, 1_000_000_000],
                1_000_000_000
            )
        );
    }
}

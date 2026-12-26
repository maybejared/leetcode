// 787. Cheapest Flights Within K Stops — Medium
// https://leetcode.com/problems/cheapest-flights-within-k-stops/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn find_cheapest_price(n: i32, flights: Vec<Vec<i32>>, src: i32, dst: i32, k: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            100,
            Solution::find_cheapest_price(
                3,
                vec![vec![0, 1, 50], vec![1, 2, 50], vec![0, 2, 150]],
                0,
                2,
                1
            )
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(
            150,
            Solution::find_cheapest_price(
                3,
                vec![vec![0, 1, 50], vec![1, 2, 50], vec![0, 2, 150]],
                0,
                2,
                0
            )
        );
    }

    #[test]
    fn case_3() {
        assert_eq!(
            -1,
            Solution::find_cheapest_price(3, vec![vec![0, 1, 50]], 0, 2, 2)
        );
    }
}

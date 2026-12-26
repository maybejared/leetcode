// 743. Network Delay Time — Medium
// https://leetcode.com/problems/network-delay-time/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn network_delay_time(times: Vec<Vec<i32>>, n: i32, k: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            5,
            Solution::network_delay_time(vec![vec![1, 2, 3], vec![1, 3, 8], vec![2, 3, 2]], 3, 1)
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(-1, Solution::network_delay_time(vec![vec![1, 2, 1]], 3, 1));
    }

    #[test]
    fn case_3() {
        assert_eq!(-1, Solution::network_delay_time(vec![vec![1, 2, 1]], 2, 2));
    }
}

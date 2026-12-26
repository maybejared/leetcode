// 134. Gas Station — Medium
// https://leetcode.com/problems/gas-station/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn can_complete_circuit(gas: Vec<i32>, cost: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            2,
            Solution::can_complete_circuit(vec![1, 2, 4], vec![2, 3, 2])
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(-1, Solution::can_complete_circuit(vec![1, 1], vec![2, 2]));
    }

    #[test]
    fn case_3() {
        assert_eq!(0, Solution::can_complete_circuit(vec![5], vec![4]));
    }
}

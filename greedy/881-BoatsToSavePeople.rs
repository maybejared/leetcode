// 881. Boats to Save People — Medium
// https://leetcode.com/problems/boats-to-save-people/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn num_rescue_boats(people: Vec<i32>, limit: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_pair() {
        assert_eq!(1, Solution::num_rescue_boats(vec![1, 2], 3));
    }

    #[test]
    fn mixed_pairings() {
        assert_eq!(3, Solution::num_rescue_boats(vec![3, 2, 2, 1], 3));
    }

    #[test]
    fn all_alone() {
        assert_eq!(4, Solution::num_rescue_boats(vec![3, 5, 3, 4], 5));
    }
}

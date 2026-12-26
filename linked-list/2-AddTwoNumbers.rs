// 2. Add Two Numbers — Medium
// https://leetcode.com/problems/add-two-numbers/

#[path = "../support/list.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn add_two_numbers(l1: List, l2: List) -> List {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            list(&[0, 0, 1]),
            Solution::add_two_numbers(list(&[5, 4]), list(&[5, 5]))
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(
            list(&[0]),
            Solution::add_two_numbers(list(&[0]), list(&[0]))
        );
    }

    #[test]
    fn case_3() {
        assert_eq!(
            list(&[0, 0, 1]),
            Solution::add_two_numbers(list(&[9, 9]), list(&[1]))
        );
    }
}

// 221. Maximal Square — Medium
// https://leetcode.com/problems/maximal-square/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn maximal_square(matrix: Vec<Vec<char>>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
#[path = "../support/assertions.rs"]
mod fixtures;

#[cfg(test)]
mod tests {
    use super::*;
    use fixtures::*;
    #[test]
    fn area_of_largest_square() {
        assert_eq!(
            4,
            Solution::maximal_square(chars(&["10100", "10111", "11111", "10010"]))
        );
    }

    #[test]
    fn no_filled_cells() {
        assert_eq!(0, Solution::maximal_square(chars(&["00", "00"])));
    }

    #[test]
    fn single_row() {
        assert_eq!(1, Solution::maximal_square(chars(&["1111"])));
    }

    #[test]
    fn whole_square() {
        assert_eq!(9, Solution::maximal_square(chars(&["111", "111", "111"])));
    }
}

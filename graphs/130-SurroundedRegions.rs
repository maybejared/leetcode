// 130. Surrounded Regions — Medium
// https://leetcode.com/problems/surrounded-regions/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn solve(board: &mut [Vec<char>]) {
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
    fn enclosed_region() {
        let mut b = chars(&["XXXX", "XOOX", "XXOX", "XOXX"]);
        Solution::solve(&mut b);
        assert_eq!(chars(&["XXXX", "XXXX", "XXXX", "XOXX"]), b);
    }

    #[test]
    fn border_connection() {
        let mut b = chars(&["OOO", "OXO", "OOO"]);
        Solution::solve(&mut b);
        assert_eq!(chars(&["OOO", "OXO", "OOO"]), b);
    }

    #[test]
    fn single_cell() {
        let mut b = chars(&["O"]);
        Solution::solve(&mut b);
        assert_eq!(chars(&["O"]), b);
    }
}

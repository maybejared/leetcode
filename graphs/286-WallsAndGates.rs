// 286. Walls And Gates — Medium
// https://leetcode.com/problems/walls-and-gates/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn walls_and_gates(rooms: &mut [Vec<i32>]) {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distance_and_walls() {
        let mut rooms = vec![vec![0, i32::MAX, -1], vec![i32::MAX, i32::MAX, i32::MAX]];
        Solution::walls_and_gates(&mut rooms);
        assert_eq!(vec![vec![0, 1, -1], vec![1, 2, 3]], rooms);
    }

    #[test]
    fn no_gates() {
        let mut rooms = vec![vec![i32::MAX, -1, i32::MAX]];
        Solution::walls_and_gates(&mut rooms);
        assert_eq!(vec![vec![i32::MAX, -1, i32::MAX]], rooms);
    }

    #[test]
    fn nearest_gate() {
        let mut rooms = vec![vec![0, i32::MAX, i32::MAX, 0]];
        Solution::walls_and_gates(&mut rooms);
        assert_eq!(vec![vec![0, 1, 1, 0]], rooms);
    }
}

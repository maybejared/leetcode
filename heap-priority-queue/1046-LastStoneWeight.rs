// 1046. Last Stone Weight — Easy
// https://leetcode.com/problems/last-stone-weight/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn last_stone_weight(stones: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(1, Solution::last_stone_weight(vec![4, 7, 2]));
    }

    #[test]
    fn case_2() {
        assert_eq!(0, Solution::last_stone_weight(vec![5, 5]));
    }

    #[test]
    fn case_3() {
        assert_eq!(9, Solution::last_stone_weight(vec![9]));
    }
}

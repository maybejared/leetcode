// 77. Combinations — Medium
// https://leetcode.com/problems/combinations/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn combine(n: i32, k: i32) -> Vec<Vec<i32>> {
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
    fn choose_two() {
        assert_groups(
            vec![
                vec![1, 2],
                vec![1, 3],
                vec![1, 4],
                vec![2, 3],
                vec![2, 4],
                vec![3, 4],
            ],
            Solution::combine(4, 2),
        );
    }

    #[test]
    fn choose_all() {
        assert_groups(vec![vec![1, 2, 3]], Solution::combine(3, 3));
    }

    #[test]
    fn singleton() {
        assert_groups(vec![vec![1]], Solution::combine(1, 1));
    }
}

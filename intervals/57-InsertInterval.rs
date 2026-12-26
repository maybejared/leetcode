// 57. Insert Interval — Medium
// https://leetcode.com/problems/insert-interval/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn insert(intervals: Vec<Vec<i32>>, new_interval: Vec<i32>) -> Vec<Vec<i32>> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            vec![vec![1, 7]],
            Solution::insert(vec![vec![1, 2], vec![5, 7]], vec![2, 6])
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(
            vec![vec![3, 4]],
            Solution::insert(Vec::<Vec<i32>>::new(), vec![3, 4])
        );
    }

    #[test]
    fn case_3() {
        assert_eq!(
            vec![vec![1, 2], vec![3, 4], vec![5, 7]],
            Solution::insert(vec![vec![1, 2], vec![5, 7]], vec![3, 4])
        );
    }
}

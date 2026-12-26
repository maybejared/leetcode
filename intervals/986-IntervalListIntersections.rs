// 986. Interval List Intersections — Medium
// https://leetcode.com/problems/interval-list-intersections/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn interval_intersection(
        first_list: Vec<Vec<i32>>,
        second_list: Vec<Vec<i32>>,
    ) -> Vec<Vec<i32>> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overlaps_and_touching_boundaries() {
        assert_eq!(
            vec![
                vec![1, 2],
                vec![5, 5],
                vec![8, 10],
                vec![15, 23],
                vec![24, 24],
                vec![25, 25]
            ],
            Solution::interval_intersection(
                vec![vec![0, 2], vec![5, 10], vec![13, 23], vec![24, 25]],
                vec![vec![1, 5], vec![8, 12], vec![15, 24], vec![25, 26]]
            )
        );
    }

    #[test]
    fn empty_second_list() {
        assert_eq!(
            Vec::<Vec<i32>>::new(),
            Solution::interval_intersection(vec![vec![1, 3]], vec![])
        );
    }

    #[test]
    fn disjoint() {
        assert_eq!(
            Vec::<Vec<i32>>::new(),
            Solution::interval_intersection(vec![vec![1, 2]], vec![vec![3, 4]])
        );
    }
}

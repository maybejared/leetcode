// 207. Course Schedule — Medium
// https://leetcode.com/problems/course-schedule/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn can_finish(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert!(Solution::can_finish(3, vec![vec![1, 0], vec![2, 1]]));
    }

    #[test]
    fn case_2() {
        assert!(!Solution::can_finish(2, vec![vec![1, 0], vec![0, 1]]));
    }

    #[test]
    fn case_3() {
        assert!(Solution::can_finish(4, Vec::<Vec<i32>>::new()));
    }
}

// 210. Course Schedule II — Medium
// https://leetcode.com/problems/course-schedule-ii/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn find_order(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> Vec<i32> {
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
    fn branching_dependencies() {
        let edges = vec![vec![1, 0], vec![2, 0], vec![3, 1], vec![3, 2]];
        assert_course_order(4, &edges, Solution::find_order(4, edges.clone()));
    }

    #[test]
    fn cycle() {
        assert_eq!(
            Vec::<i32>::new(),
            Solution::find_order(2, vec![vec![1, 0], vec![0, 1]])
        );
    }

    #[test]
    fn independent_courses() {
        assert_course_order(3, &[], Solution::find_order(3, vec![]));
    }
}

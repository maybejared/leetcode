// 621. Task Scheduler — Medium
// https://leetcode.com/problems/task-scheduler/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn least_interval(tasks: Vec<char>, n: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            7,
            Solution::least_interval(vec!['A', 'A', 'A', 'B', 'B'], 2)
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(3, Solution::least_interval(vec!['A', 'A', 'B'], 0));
    }

    #[test]
    fn case_3() {
        assert_eq!(3, Solution::least_interval(vec!['A', 'B', 'C'], 4));
    }
}

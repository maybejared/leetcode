// 252. Meeting Rooms — Easy
// https://leetcode.com/problems/meeting-rooms/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn can_attend_meetings(intervals: Vec<Vec<i32>>) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert!(!Solution::can_attend_meetings(vec![vec![1, 5], vec![4, 7]]));
    }

    #[test]
    fn case_2() {
        assert!(Solution::can_attend_meetings(vec![vec![1, 3], vec![3, 5]]));
    }

    #[test]
    fn case_3() {
        assert!(Solution::can_attend_meetings(Vec::<Vec<i32>>::new()));
    }
}

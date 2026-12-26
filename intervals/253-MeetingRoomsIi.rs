// 253. Meeting Rooms II — Medium
// https://leetcode.com/problems/meeting-rooms-ii/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn min_meeting_rooms(intervals: Vec<Vec<i32>>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            3,
            Solution::min_meeting_rooms(vec![vec![1, 5], vec![2, 6], vec![3, 7]])
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(1, Solution::min_meeting_rooms(vec![vec![1, 3], vec![3, 5]]));
    }

    #[test]
    fn case_3() {
        assert_eq!(0, Solution::min_meeting_rooms(Vec::<Vec<i32>>::new()));
    }
}

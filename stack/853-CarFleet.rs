// 853. Car Fleet — Medium
// https://leetcode.com/problems/car-fleet/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn car_fleet(target: i32, position: Vec<i32>, speed: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(1, Solution::car_fleet(10, vec![0, 4], vec![2, 1]));
    }

    #[test]
    fn case_2() {
        assert_eq!(2, Solution::car_fleet(10, vec![0, 4], vec![1, 2]));
    }

    #[test]
    fn case_3() {
        assert_eq!(1, Solution::car_fleet(10, vec![8], vec![3]));
    }
}

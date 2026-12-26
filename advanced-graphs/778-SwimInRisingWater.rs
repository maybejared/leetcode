// 778. Swim In Rising Water — Hard
// https://leetcode.com/problems/swim-in-rising-water/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn swim_in_water(grid: Vec<Vec<i32>>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(3, Solution::swim_in_water(vec![vec![0, 2], vec![1, 3]]));
    }

    #[test]
    fn case_2() {
        assert_eq!(0, Solution::swim_in_water(vec![vec![0]]));
    }

    #[test]
    fn case_3() {
        assert_eq!(3, Solution::swim_in_water(vec![vec![3, 2], vec![0, 1]]));
    }
}

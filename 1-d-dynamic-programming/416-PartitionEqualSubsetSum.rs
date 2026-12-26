// 416. Partition Equal Subset Sum — Medium
// https://leetcode.com/problems/partition-equal-subset-sum/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn can_partition(nums: Vec<i32>) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert!(!Solution::can_partition(vec![2, 2, 3, 5]));
    }

    #[test]
    fn case_2() {
        assert!(Solution::can_partition(vec![1, 2, 3, 4]));
    }

    #[test]
    fn case_3() {
        assert!(!Solution::can_partition(vec![1, 2]));
    }
}

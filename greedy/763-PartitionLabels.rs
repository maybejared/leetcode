// 763. Partition Labels — Medium
// https://leetcode.com/problems/partition-labels/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn partition_labels(s: String) -> Vec<i32> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            vec![3, 4],
            Solution::partition_labels("abacddc".to_string())
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(vec![4], Solution::partition_labels("aaaa".to_string()));
    }

    #[test]
    fn case_3() {
        assert_eq!(
            vec![1, 1, 1, 1],
            Solution::partition_labels("abcd".to_string())
        );
    }
}

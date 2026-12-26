// 1899. Merge Triplets to Form Target Triplet — Medium
// https://leetcode.com/problems/merge-triplets-to-form-target-triplet/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn merge_triplets(triplets: Vec<Vec<i32>>, target: Vec<i32>) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert!(Solution::merge_triplets(
            vec![vec![1, 3, 2], vec![2, 2, 4]],
            vec![2, 3, 4]
        ));
    }

    #[test]
    fn case_2() {
        assert!(!Solution::merge_triplets(
            vec![vec![2, 4, 4], vec![1, 3, 2]],
            vec![2, 3, 4]
        ));
    }

    #[test]
    fn case_3() {
        assert!(Solution::merge_triplets(vec![vec![2, 3, 4]], vec![2, 3, 4]));
    }
}

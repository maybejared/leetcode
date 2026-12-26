// 228. Summary Ranges — Easy
// https://leetcode.com/problems/summary-ranges/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn summary_ranges(nums: Vec<i32>) -> Vec<String> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separate_ranges() {
        assert_eq!(
            vec!["0->2".to_string(), "4->5".to_string(), "7".to_string()],
            Solution::summary_ranges(vec![0, 1, 2, 4, 5, 7])
        );
    }

    #[test]
    fn empty() {
        assert_eq!(Vec::<String>::new(), Solution::summary_ranges(vec![]));
    }

    #[test]
    fn integer_boundaries() {
        assert_eq!(
            vec!["-2147483648".to_string(), "2147483647".to_string()],
            Solution::summary_ranges(vec![i32::MIN, i32::MAX])
        );
    }
}

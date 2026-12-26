// 767. Reorganize String — Medium
// https://leetcode.com/problems/reorganize-string/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn reorganize_string(s: String) -> String {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn valid_rearrangement() {
        let input = "aab";
        let result = Solution::reorganize_string(input.to_string());
        let mut expected: Vec<_> = input.chars().collect();
        let mut actual: Vec<_> = result.chars().collect();
        assert!(actual.windows(2).all(|pair| pair[0] != pair[1]));
        expected.sort();
        actual.sort();
        assert_eq!(expected, actual);
    }

    #[test]
    fn impossible() {
        assert_eq!(
            "".to_string(),
            Solution::reorganize_string("aaab".to_string())
        );
    }

    #[test]
    fn multiple_valid_answers() {
        let input = "vvvlo";
        let result = Solution::reorganize_string(input.to_string());
        let mut expected: Vec<_> = input.chars().collect();
        let mut actual: Vec<_> = result.chars().collect();
        assert!(actual.windows(2).all(|pair| pair[0] != pair[1]));
        expected.sort();
        actual.sort();
        assert_eq!(expected, actual);
    }

    #[test]
    fn singleton() {
        assert_eq!(
            "a".to_string(),
            Solution::reorganize_string("a".to_string())
        );
    }
}

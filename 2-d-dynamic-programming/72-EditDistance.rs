// 72. Edit Distance — Medium
// https://leetcode.com/problems/edit-distance/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn min_distance(word1: String, word2: String) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            1,
            Solution::min_distance("cat".to_string(), "cut".to_string())
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(3, Solution::min_distance("".to_string(), "abc".to_string()));
    }

    #[test]
    fn case_3() {
        assert_eq!(
            0,
            Solution::min_distance("same".to_string(), "same".to_string())
        );
    }

    #[test]
    fn case_4() {
        assert_eq!(
            2,
            Solution::min_distance("abc".to_string(), "yabd".to_string())
        );
    }
}

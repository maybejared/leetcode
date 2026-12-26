// 17. Letter Combinations of a Phone Number — Medium
// https://leetcode.com/problems/letter-combinations-of-a-phone-number/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn letter_combinations(digits: String) -> Vec<String> {
        todo!()
    }
}

#[cfg(test)]
#[path = "../support/assertions.rs"]
mod fixtures;

#[cfg(test)]
mod tests {
    use super::*;
    use fixtures::*;
    #[test]
    fn case_1() {
        assert_unordered(
            vec![
                "ag".to_string(),
                "ah".to_string(),
                "ai".to_string(),
                "bg".to_string(),
                "bh".to_string(),
                "bi".to_string(),
                "cg".to_string(),
                "ch".to_string(),
                "ci".to_string(),
            ],
            Solution::letter_combinations("24".to_string()),
        );
    }

    #[test]
    fn case_2() {
        assert_unordered(
            Vec::<String>::new(),
            Solution::letter_combinations("".to_string()),
        );
    }

    #[test]
    fn case_3() {
        assert_unordered(
            vec![
                "p".to_string(),
                "q".to_string(),
                "r".to_string(),
                "s".to_string(),
            ],
            Solution::letter_combinations("7".to_string()),
        );
    }
}

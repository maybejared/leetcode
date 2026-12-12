// 424. Longest Repeating Character Replacement — Medium
// https://leetcode.com/problems/longest-repeating-character-replacement/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn character_replacement(s: String, k: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(4, Solution::character_replacement("ABBBAC".to_string(), 1));
    }

    #[test]
    fn case_2() {
        assert_eq!(1, Solution::character_replacement("ABAB".to_string(), 0));
    }

    #[test]
    fn case_3() {
        assert_eq!(4, Solution::character_replacement("AAAA".to_string(), 2));
    }
}

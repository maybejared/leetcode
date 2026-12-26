// 271. Encode and Decode Strings — Medium
// https://leetcode.com/problems/encode-and-decode-strings/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn encode(strs: Vec<String>) -> String {
        todo!()
    }
    pub fn decode(s: String) -> Vec<String> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ordinary_strings() {
        let input = vec!["red".to_string(), "blue".to_string()];
        let encoded = Solution::encode(input.clone());
        assert_eq!(input, Solution::decode(encoded));
    }

    #[test]
    fn empty_list() {
        let input = Vec::<String>::new();
        let encoded = Solution::encode(input.clone());
        assert_eq!(input, Solution::decode(encoded));
    }

    #[test]
    fn delimiters_and_empty_strings() {
        let input = vec![
            "".to_string(),
            "3#cat".to_string(),
            "a:b".to_string(),
            "".to_string(),
            "🦊".to_string(),
            "雪".to_string(),
        ];
        let encoded = Solution::encode(input.clone());
        assert_eq!(input, Solution::decode(encoded));
    }
}

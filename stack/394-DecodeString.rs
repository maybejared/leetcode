// 394. Decode String — Medium
// https://leetcode.com/problems/decode-string/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn decode_string(s: String) -> String {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn adjacent_groups() {
        assert_eq!(
            "aaabcbc".to_string(),
            Solution::decode_string("3[a]2[bc]".to_string())
        );
    }

    #[test]
    fn nested_groups() {
        assert_eq!(
            "accaccacc".to_string(),
            Solution::decode_string("3[a2[c]]".to_string())
        );
    }

    #[test]
    fn literal_suffix() {
        assert_eq!(
            "abcabccdcdcdef".to_string(),
            Solution::decode_string("2[abc]3[cd]ef".to_string())
        );
    }

    #[test]
    fn multi_digit_count() {
        assert_eq!(
            "aaaaaaaaaa".to_string(),
            Solution::decode_string("10[a]".to_string())
        );
    }
}

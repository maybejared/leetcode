// 269. Alien Dictionary — Hard
// https://leetcode.com/problems/alien-dictionary/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn alien_order(words: Vec<String>) -> String {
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
    fn multiple_valid_orders() {
        let words = vec![
            "za".to_string(),
            "zb".to_string(),
            "ca".to_string(),
            "cb".to_string(),
        ];
        assert_alien_order(&words, Solution::alien_order(words.clone()));
    }

    #[test]
    fn cycle() {
        assert_eq!(
            "".to_string(),
            Solution::alien_order(vec!["a".to_string(), "b".to_string(), "a".to_string()])
        );
    }

    #[test]
    fn invalid_prefix() {
        assert_eq!(
            "".to_string(),
            Solution::alien_order(vec!["abc".to_string(), "ab".to_string()])
        );
    }

    #[test]
    fn all_characters_retained() {
        let words = vec!["abc".to_string()];
        assert_alien_order(&words, Solution::alien_order(words.clone()));
    }
}

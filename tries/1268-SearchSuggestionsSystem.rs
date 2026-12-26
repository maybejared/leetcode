// 1268. Search Suggestions System — Medium
// https://leetcode.com/problems/search-suggestions-system/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn suggested_products(products: Vec<String>, search_word: String) -> Vec<Vec<String>> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lexicographic_top_three() {
        assert_eq!(
            vec![
                vec![
                    "mobile".to_string(),
                    "moneypot".to_string(),
                    "monitor".to_string()
                ],
                vec![
                    "mobile".to_string(),
                    "moneypot".to_string(),
                    "monitor".to_string()
                ],
                vec!["mouse".to_string(), "mousepad".to_string()],
                vec!["mouse".to_string(), "mousepad".to_string()],
                vec!["mouse".to_string(), "mousepad".to_string()]
            ],
            Solution::suggested_products(
                vec![
                    "mobile".to_string(),
                    "mouse".to_string(),
                    "moneypot".to_string(),
                    "monitor".to_string(),
                    "mousepad".to_string()
                ],
                "mouse".to_string()
            )
        );
    }

    #[test]
    fn no_matching_prefix() {
        assert_eq!(
            vec![Vec::<String>::new(), Vec::<String>::new()],
            Solution::suggested_products(vec!["havana".to_string()], "ab".to_string())
        );
    }

    #[test]
    fn single_product() {
        assert_eq!(
            vec![
                vec!["cat".to_string()],
                vec!["cat".to_string()],
                vec!["cat".to_string()]
            ],
            Solution::suggested_products(vec!["cat".to_string()], "cat".to_string())
        );
    }
}

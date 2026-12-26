// 721. Accounts Merge — Medium
// https://leetcode.com/problems/accounts-merge/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn accounts_merge(accounts: Vec<Vec<String>>) -> Vec<Vec<String>> {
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
    fn shared_email_merges_accounts() {
        let result = Solution::accounts_merge(vec![
            vec![
                "John".to_string(),
                "johnsmith@mail.com".to_string(),
                "john_newyork@mail.com".to_string(),
            ],
            vec![
                "John".to_string(),
                "johnsmith@mail.com".to_string(),
                "john00@mail.com".to_string(),
            ],
            vec!["Mary".to_string(), "mary@mail.com".to_string()],
            vec!["John".to_string(), "johnnybravo@mail.com".to_string()],
        ]);
        assert_unordered(
            vec![
                vec![
                    "John".to_string(),
                    "john00@mail.com".to_string(),
                    "john_newyork@mail.com".to_string(),
                    "johnsmith@mail.com".to_string(),
                ],
                vec!["Mary".to_string(), "mary@mail.com".to_string()],
                vec!["John".to_string(), "johnnybravo@mail.com".to_string()],
            ],
            result,
        );
    }

    #[test]
    fn transitive_merging() {
        assert_unordered(
            vec![vec![
                "A".to_string(),
                "a@x.com".to_string(),
                "b@x.com".to_string(),
                "c@x.com".to_string(),
                "d@x.com".to_string(),
            ]],
            Solution::accounts_merge(vec![
                vec![
                    "A".to_string(),
                    "a@x.com".to_string(),
                    "b@x.com".to_string(),
                ],
                vec![
                    "A".to_string(),
                    "c@x.com".to_string(),
                    "d@x.com".to_string(),
                ],
                vec![
                    "A".to_string(),
                    "b@x.com".to_string(),
                    "c@x.com".to_string(),
                ],
            ]),
        );
    }
}

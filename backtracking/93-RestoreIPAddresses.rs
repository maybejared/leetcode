// 93. Restore IP Addresses — Medium
// https://leetcode.com/problems/restore-ip-addresses/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn restore_ip_addresses(s: String) -> Vec<String> {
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
    fn two_valid_addresses() {
        assert_unordered(
            vec!["255.255.11.135".to_string(), "255.255.111.35".to_string()],
            Solution::restore_ip_addresses("25525511135".to_string()),
        );
    }

    #[test]
    fn zeros() {
        assert_unordered(
            vec!["0.0.0.0".to_string()],
            Solution::restore_ip_addresses("0000".to_string()),
        );
    }

    #[test]
    fn leading_zero_handling() {
        assert_unordered(
            vec!["0.10.0.10".to_string(), "0.100.1.0".to_string()],
            Solution::restore_ip_addresses("010010".to_string()),
        );
    }

    #[test]
    fn too_short() {
        assert_unordered(
            Vec::<String>::new(),
            Solution::restore_ip_addresses("123".to_string()),
        );
    }
}

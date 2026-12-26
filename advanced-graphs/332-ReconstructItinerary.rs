// 332. Reconstruct Itinerary — Hard
// https://leetcode.com/problems/reconstruct-itinerary/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn find_itinerary(tickets: Vec<Vec<String>>) -> Vec<String> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_1() {
        assert_eq!(
            vec![
                "JFK".to_string(),
                "AAA".to_string(),
                "JFK".to_string(),
                "BBB".to_string()
            ],
            Solution::find_itinerary(vec![
                vec!["JFK".to_string(), "BBB".to_string()],
                vec!["JFK".to_string(), "AAA".to_string()],
                vec!["AAA".to_string(), "JFK".to_string()]
            ])
        );
    }

    #[test]
    fn case_2() {
        assert_eq!(
            vec![
                "JFK".to_string(),
                "AAA".to_string(),
                "JFK".to_string(),
                "AAA".to_string()
            ],
            Solution::find_itinerary(vec![
                vec!["JFK".to_string(), "AAA".to_string()],
                vec!["AAA".to_string(), "JFK".to_string()],
                vec!["JFK".to_string(), "AAA".to_string()]
            ])
        );
    }

    #[test]
    fn case_3() {
        assert_eq!(
            vec!["JFK".to_string(), "LAX".to_string()],
            Solution::find_itinerary(vec![vec!["JFK".to_string(), "LAX".to_string()]])
        );
    }
}

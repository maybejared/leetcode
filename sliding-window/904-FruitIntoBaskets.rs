// 904. Fruit Into Baskets — Medium
// https://leetcode.com/problems/fruit-into-baskets/

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn total_fruit(fruits: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_types() {
        assert_eq!(3, Solution::total_fruit(vec![1, 2, 1]));
    }

    #[test]
    fn third_type() {
        assert_eq!(3, Solution::total_fruit(vec![0, 1, 2, 2]));
    }

    #[test]
    fn repeated_shrinking() {
        assert_eq!(4, Solution::total_fruit(vec![1, 2, 3, 2, 2]));
    }

    #[test]
    fn failed_test_case() {
        assert_eq!(
            5,
            Solution::total_fruit(vec![3, 3, 3, 1, 2, 1, 1, 2, 3, 3, 4])
        );
    }

    #[test]
    fn value_at_end() {
        assert_eq!(4, Solution::total_fruit(vec![0, 0, 1, 1]));
    }

    #[test]
    fn new_pair_dynamic_shift() {
        assert_eq!(5, Solution::total_fruit(vec![0, 1, 6, 6, 4, 4, 6]));
    }
}

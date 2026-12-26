// 303. Range Sum Query Immutable — Easy
// https://leetcode.com/problems/range-sum-query-immutable/

struct NumArray;

#[allow(unused_variables)]
impl NumArray {
    pub fn new(nums: Vec<i32>) -> Self {
        todo!()
    }
    pub fn sum_range(&self, left: i32, right: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn multiple_queries() {
        let query = NumArray::new(vec![-2, 0, 3, -5, 2, -1]);
        assert_eq!(1, query.sum_range(0, 2));
        assert_eq!(-1, query.sum_range(2, 5));
        assert_eq!(-3, query.sum_range(0, 5));
    }

    #[test]
    fn single_element_range() {
        let query = NumArray::new(vec![4]);
        assert_eq!(4, query.sum_range(0, 0));
    }
}

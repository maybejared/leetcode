// 703. Kth Largest Element In a Stream — Easy
// https://leetcode.com/problems/kth-largest-element-in-a-stream/

struct KthLargest;

#[allow(unused_variables)]
impl KthLargest {
    pub fn new(k: i32, nums: Vec<i32>) -> Self {
        todo!()
    }
    pub fn add(&mut self, val: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stream() {
        let mut s = KthLargest::new(3, vec![5, 2, 8]);
        assert_eq!(2, s.add(1));
        assert_eq!(5, s.add(9));
        assert_eq!(8, s.add(10));
    }

    #[test]
    fn empty_initial_stream() {
        let mut s = KthLargest::new(1, vec![]);
        assert_eq!(-4, s.add(-4));
        assert_eq!(2, s.add(2));
        assert_eq!(2, s.add(1));
    }

    #[test]
    fn duplicates() {
        let mut s = KthLargest::new(2, vec![3, 3]);
        assert_eq!(3, s.add(3));
        assert_eq!(3, s.add(4));
    }
}

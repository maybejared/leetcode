// 295. Find Median From Data Stream — Hard
// https://leetcode.com/problems/find-median-from-data-stream/

struct MedianFinder;

#[allow(unused_variables)]
impl MedianFinder {
    pub fn new() -> Self {
        todo!()
    }
    pub fn add_num(&mut self, num: i32) {
        todo!()
    }
    pub fn find_median(&self) -> f64 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn odd_and_even() {
        let mut m = MedianFinder::new();
        m.add_num(6);
        assert_eq!(6.0, m.find_median());
        m.add_num(2);
        assert_eq!(4.0, m.find_median());
        m.add_num(4);
        assert_eq!(4.0, m.find_median());
    }

    #[test]
    fn negative_and_duplicate() {
        let mut m = MedianFinder::new();
        m.add_num(-3);
        m.add_num(-3);
        m.add_num(1);
        assert_eq!(-3.0, m.find_median());
        m.add_num(5);
        assert_eq!(-1.0, m.find_median());
    }

    #[test]
    fn out_of_order() {
        let mut m = MedianFinder::new();
        for value in [9, 1, 7, 3] {
            m.add_num(value);
        }
        assert_eq!(5.0, m.find_median());
    }
}

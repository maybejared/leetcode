// 2013. Detect Squares — Medium
// https://leetcode.com/problems/detect-squares/

struct DetectSquares;

#[allow(unused_variables)]
impl DetectSquares {
    pub fn new() -> Self {
        todo!()
    }
    pub fn add(&mut self, point: Vec<i32>) {
        todo!()
    }
    pub fn count(&self, point: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn square_and_duplicates() {
        let mut d = DetectSquares::new();
        d.add(vec![0, 1]);
        d.add(vec![1, 0]);
        d.add(vec![1, 1]);
        assert_eq!(1, d.count(vec![0, 0]));
        d.add(vec![1, 1]);
        assert_eq!(2, d.count(vec![0, 0]));
    }

    #[test]
    fn no_square() {
        let mut d = DetectSquares::new();
        d.add(vec![1, 1]);
        assert_eq!(0, d.count(vec![0, 0]));
    }

    #[test]
    fn query_point_does_not_multiply_count() {
        let mut d = DetectSquares::new();
        for value in [vec![0, 0], vec![0, 0], vec![0, 2], vec![2, 0], vec![2, 2]] {
            d.add(value);
        }
        assert_eq!(1, d.count(vec![0, 0]));
    }
}

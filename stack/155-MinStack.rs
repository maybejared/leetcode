// 155. Min Stack — Medium
// https://leetcode.com/problems/min-stack/

struct MinStack;

#[allow(unused_variables)]
impl MinStack {
    pub fn new() -> Self {
        todo!()
    }
    pub fn push(&mut self, val: i32) {
        todo!()
    }
    pub fn pop(&mut self) {
        todo!()
    }
    pub fn top(&self) -> i32 {
        todo!()
    }
    pub fn get_min(&self) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn minimum_changes() {
        let mut s = MinStack::new();
        s.push(4);
        s.push(-1);
        s.push(2);
        assert_eq!(-1, s.get_min());
        assert_eq!(2, s.top());
        s.pop();
        s.pop();
        assert_eq!(4, s.get_min());
    }

    #[test]
    fn duplicate_minima() {
        let mut s = MinStack::new();
        s.push(-3);
        s.push(-3);
        s.pop();
        assert_eq!(-3, s.get_min());
        assert_eq!(-3, s.top());
    }

    #[test]
    fn reuse_empty_stack() {
        let mut s = MinStack::new();
        s.push(1);
        s.pop();
        s.push(8);
        assert_eq!(8, s.top());
        assert_eq!(8, s.get_min());
    }
}

// 981. Time Based Key Value Store — Medium
// https://leetcode.com/problems/time-based-key-value-store/

struct TimeMap;

#[allow(unused_variables)]
impl TimeMap {
    pub fn new() -> Self {
        todo!()
    }
    pub fn set(&mut self, key: String, value: String, timestamp: i32) {
        todo!()
    }
    pub fn get(&self, key: String, timestamp: i32) -> String {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timestamps() {
        let mut s = TimeMap::new();
        s.set("x".to_string(), "old".to_string(), 2);
        s.set("x".to_string(), "new".to_string(), 7);
        assert_eq!("".to_string(), s.get("x".to_string(), 1));
        assert_eq!("old".to_string(), s.get("x".to_string(), 2));
        assert_eq!("old".to_string(), s.get("x".to_string(), 6));
        assert_eq!("new".to_string(), s.get("x".to_string(), 20));
    }

    #[test]
    fn missing_key() {
        assert_eq!("".to_string(), TimeMap::new().get("missing".to_string(), 5));
    }

    #[test]
    fn independent_keys() {
        let mut s = TimeMap::new();
        s.set("a".to_string(), "one".to_string(), 1);
        s.set("b".to_string(), "two".to_string(), 2);
        assert_eq!("one".to_string(), s.get("a".to_string(), 9));
        assert_eq!("two".to_string(), s.get("b".to_string(), 9));
    }
}

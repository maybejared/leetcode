// 146. LRU Cache — Medium
// https://leetcode.com/problems/lru-cache/

struct LRUCache;

#[allow(unused_variables)]
impl LRUCache {
    pub fn new(capacity: i32) -> Self {
        todo!()
    }
    pub fn get(&mut self, key: i32) -> i32 {
        todo!()
    }
    pub fn put(&mut self, key: i32, value: i32) {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn get_updates_recency() {
        let mut c = LRUCache::new(2);
        c.put(1, 10);
        c.put(2, 20);
        assert_eq!(10, c.get(1));
        c.put(3, 30);
        assert_eq!(-1, c.get(2));
        assert_eq!(30, c.get(3));
    }

    #[test]
    fn overwrite_updates_recency() {
        let mut c = LRUCache::new(2);
        c.put(1, 10);
        c.put(2, 20);
        c.put(1, 11);
        c.put(3, 30);
        assert_eq!(11, c.get(1));
        assert_eq!(-1, c.get(2));
    }

    #[test]
    fn capacity_one() {
        let mut c = LRUCache::new(1);
        assert_eq!(-1, c.get(7));
        c.put(7, 70);
        c.put(8, 80);
        assert_eq!(-1, c.get(7));
        assert_eq!(80, c.get(8));
    }
}

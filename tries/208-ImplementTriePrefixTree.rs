// 208. Implement Trie Prefix Tree — Medium
// https://leetcode.com/problems/implement-trie-prefix-tree/

struct Trie;

#[allow(unused_variables)]
impl Trie {
    pub fn new() -> Self {
        todo!()
    }
    pub fn insert(&mut self, word: String) {
        todo!()
    }
    pub fn search(&self, word: String) -> bool {
        todo!()
    }
    pub fn starts_with(&self, prefix: String) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn word_versus_prefix() {
        let mut t = Trie::new();
        t.insert("train".to_string());
        assert!(t.search("train".to_string()));
        assert!(!t.search("tra".to_string()));
        assert!(t.starts_with("tra".to_string()));
        t.insert("tra".to_string());
        assert!(t.search("tra".to_string()));
    }

    #[test]
    fn missing_words() {
        let mut t = Trie::new();
        assert!(!t.search("x".to_string()));
        t.insert("cat".to_string());
        assert!(!t.starts_with("cae".to_string()));
    }

    #[test]
    fn duplicate_insertion() {
        let mut t = Trie::new();
        t.insert("a".to_string());
        t.insert("a".to_string());
        assert!(t.search("a".to_string()));
        assert!(!t.search("aa".to_string()));
    }
}

// 211. Design Add And Search Words Data Structure — Medium
// https://leetcode.com/problems/design-add-and-search-words-data-structure/

struct WordDictionary;

#[allow(unused_variables)]
impl WordDictionary {
    pub fn new() -> Self {
        todo!()
    }
    pub fn add_word(&mut self, word: String) {
        todo!()
    }
    pub fn search(&self, word: String) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wildcards() {
        let mut d = WordDictionary::new();
        d.add_word("cat".to_string());
        d.add_word("car".to_string());
        assert!(d.search("ca.".to_string()));
        assert!(d.search(".at".to_string()));
        assert!(!d.search("..".to_string()));
        assert!(!d.search("dog".to_string()));
    }

    #[test]
    fn all_wildcards() {
        let mut d = WordDictionary::new();
        d.add_word("xy".to_string());
        assert!(d.search("..".to_string()));
        assert!(!d.search("...".to_string()));
    }

    #[test]
    fn prefix_is_not_word() {
        let mut d = WordDictionary::new();
        d.add_word("apple".to_string());
        assert!(!d.search("app".to_string()));
        d.add_word("app".to_string());
        assert!(d.search("app".to_string()));
    }
}

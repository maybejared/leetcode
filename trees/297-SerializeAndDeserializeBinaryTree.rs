// 297. Serialize And Deserialize Binary Tree — Hard
// https://leetcode.com/problems/serialize-and-deserialize-binary-tree/

#[path = "../support/tree.rs"]
pub mod nodes;
use nodes::*;

struct Codec;

#[allow(unused_variables)]
impl Codec {
    pub fn new() -> Self {
        todo!()
    }
    pub fn serialize(&self, root: Tree) -> String {
        todo!()
    }
    pub fn deserialize(&self, data: String) -> Tree {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sparse_tree() {
        let original = tree(&[Some(4), Some(-2), Some(9), None, Some(3), Some(8)]);
        let encoded = Codec::new().serialize(original.clone());
        assert_eq!(original, Codec::new().deserialize(encoded));
    }

    #[test]
    fn empty_tree() {
        let original = None;
        let encoded = Codec::new().serialize(original.clone());
        assert_eq!(original, Codec::new().deserialize(encoded));
    }

    #[test]
    fn duplicates() {
        let original = tree(&[Some(1), Some(1), Some(1)]);
        let encoded = Codec::new().serialize(original.clone());
        assert_eq!(original, Codec::new().deserialize(encoded));
    }
}

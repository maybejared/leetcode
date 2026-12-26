// 133. Clone Graph — Medium
// https://leetcode.com/problems/clone-graph/

#[path = "../support/graph_node.rs"]
pub mod nodes;
use nodes::*;

pub struct Solution;

#[allow(unused_variables)]
impl Solution {
    pub fn clone_graph(node: Graph) -> Graph {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cycle() {
        let a = Node::new(1);
        let b = Node::new(2);
        let c = Node::new(3);
        a.borrow_mut().neighbors = vec![b.clone(), c.clone()];
        b.borrow_mut().neighbors = vec![a.clone(), c.clone()];
        c.borrow_mut().neighbors = vec![a.clone(), b.clone()];
        let first = Solution::clone_graph(Some(a.clone())).unwrap();
        assert_eq!(first.borrow().val, 1);
        let mut neighbors = first.borrow().neighbors.clone();
        neighbors.sort_by_key(|node| node.borrow().val);
        let [second, third] = neighbors.as_slice() else {
            panic!("expected two neighbors")
        };
        assert_eq!((second.borrow().val, third.borrow().val), (2, 3));
        for (copy, adjacent) in [
            (&first, [second, third]),
            (second, [&first, third]),
            (third, [&first, second]),
        ] {
            for original in [&a, &b, &c] {
                assert!(!std::rc::Rc::ptr_eq(copy, original));
            }
            let edges = &copy.borrow().neighbors;
            assert_eq!(edges.len(), 2);
            for target in adjacent {
                assert!(edges.iter().any(|node| std::rc::Rc::ptr_eq(node, target)));
            }
        }
    }

    #[test]
    fn isolated_node() {
        let a = Node::new(1);
        let copy = Solution::clone_graph(Some(a.clone())).unwrap();
        assert!(!std::rc::Rc::ptr_eq(&copy, &a));
        assert_eq!(copy.borrow().val, 1);
        assert!(copy.borrow().neighbors.is_empty());
    }

    #[test]
    fn empty() {
        assert!(Solution::clone_graph(None).is_none());
    }
}

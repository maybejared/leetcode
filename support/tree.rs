use std::{cell::RefCell, collections::VecDeque, rc::Rc};

pub type Tree = Option<Rc<RefCell<TreeNode>>>;

#[derive(Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub val: i32,
    pub left: Tree,
    pub right: Tree,
}

pub fn tree(values: &[Option<i32>]) -> Tree {
    let mut nodes = values.iter().map(|value| {
        value.map(|val| {
            Rc::new(RefCell::new(TreeNode {
                val,
                left: None,
                right: None,
            }))
        })
    });
    let root = nodes.next().flatten()?;
    let mut queue = VecDeque::from([root.clone()]);
    while let Some(parent) = queue.pop_front() {
        let left = nodes.next().flatten();
        let right = nodes.next().flatten();
        queue.extend(left.iter().chain(&right).cloned());
        let mut parent = parent.borrow_mut();
        parent.left = left;
        parent.right = right;
    }
    Some(root)
}

use std::{cell::RefCell, rc::Rc};
pub type Graph = Option<Rc<RefCell<Node>>>;

pub struct Node {
    pub val: i32,
    pub neighbors: Vec<Rc<RefCell<Node>>>,
}

impl Node {
    pub fn new(val: i32) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Self {
            val,
            neighbors: vec![],
        }))
    }
}

use std::{cell::RefCell, rc::Rc};
pub type RandomList = Option<Rc<RefCell<Node>>>;

pub struct Node {
    pub val: i32,
    pub next: RandomList,
    pub random: RandomList,
}

impl Node {
    pub fn new(val: i32) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Self {
            val,
            next: None,
            random: None,
        }))
    }
}

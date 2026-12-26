use std::{cell::RefCell, rc::Rc};

pub type SharedList = Option<Rc<RefCell<ListNode>>>;

pub struct ListNode {
    pub val: i32,
    pub next: SharedList,
}

pub fn shared_list(values: &[i32]) -> SharedList {
    values.iter().rev().fold(None, |next, &val| {
        Some(Rc::new(RefCell::new(ListNode { val, next })))
    })
}

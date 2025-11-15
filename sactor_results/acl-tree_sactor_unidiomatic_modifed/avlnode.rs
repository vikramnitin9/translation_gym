use std::cell::RefCell;
use std::rc::Rc;
#[derive(Debug, Clone)]
pub struct AvlNode {
    pub left: Option<Rc<RefCell<AvlNode>>>,
    pub right: Option<Rc<RefCell<AvlNode>>>,
    pub parent: Option<Rc<RefCell<AvlNode>>>,
    pub bf: i8,
    pub data: Option<*mut libc::c_void>,
}
impl AvlNode {
    pub fn new() -> Self {
        AvlNode {
            left: None,
            right: None,
            parent: None,
            bf: 0,
            data: None,
        }
    }
}

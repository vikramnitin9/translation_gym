use std::cell::RefCell;
use std::rc::{Rc, Weak};
#[derive(Clone, Debug)]
pub struct AvlTree {
    pub compare: Option<extern "C" fn(&libc::c_void, &libc::c_void) -> libc::c_int>,
    pub print: Option<extern "C" fn(&mut libc::c_void)>,
    pub destroy: Option<extern "C" fn(&mut libc::c_void)>,
    pub root: AvlNode,
    pub nil: AvlNode,
    pub min: Option<Weak<RefCell<AvlNode>>>,
}
impl AvlTree {
    pub fn new() -> Self {
        AvlTree {
            compare: None,
            print: None,
            destroy: None,
            root: AvlNode::new(),
            nil: AvlNode::new(),
            min: None,
        }
    }
}

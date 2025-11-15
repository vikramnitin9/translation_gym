#[repr(C)]
pub enum AvlTraversal {
    Preorder,
    Inorder,
    Postorder,
}
impl AvlTraversal {
    fn from_c_int(value: libc::c_int) -> Option<Self> {
        match value {
            0 => Some(AvlTraversal::Preorder),
            1 => Some(AvlTraversal::Inorder),
            2 => Some(AvlTraversal::Postorder),
            _ => None,
        }
    }
    fn as_c_int(&self) -> libc::c_int {
        match self {
            AvlTraversal::Preorder => 0,
            AvlTraversal::Inorder => 1,
            AvlTraversal::Postorder => 2,
        }
    }
}

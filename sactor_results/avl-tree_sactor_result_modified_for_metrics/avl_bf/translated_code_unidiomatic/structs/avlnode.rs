#[derive(Copy, Clone, Debug)]
#[repr(C)]
pub struct avlnode {
    pub left: *mut avlnode,
    pub right: *mut avlnode,
    pub parent: *mut avlnode,
    pub bf: libc::c_schar,
    pub data: *mut libc::c_void,
}

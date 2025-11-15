#[derive(Copy, Clone, Debug)]
#[repr(C)]
pub struct avltree {
    pub compare:
        Option<unsafe extern "C" fn(*const libc::c_void, *const libc::c_void) -> libc::c_int>,
    pub print: Option<unsafe extern "C" fn(*mut libc::c_void) -> ()>,
    pub destroy: Option<unsafe extern "C" fn(*mut libc::c_void) -> ()>,
    pub root: avlnode,
    pub nil: avlnode,
    pub min: *mut avlnode,
}

use libc;
use std::ptr;
pub unsafe fn avl_create(
    compare_func: Option<
        unsafe extern "C" fn(*const libc::c_void, *const libc::c_void) -> libc::c_int,
    >,
    destroy_func: Option<unsafe extern "C" fn(*mut libc::c_void) -> ()>,
) -> *mut avltree {
    let avlt = libc::malloc(std::mem::size_of::<avltree>()) as *mut avltree;
    if avlt.is_null() {
        return ptr::null_mut();
    }
    (*avlt).compare = compare_func;
    (*avlt).destroy = destroy_func;
    (*avlt).nil.left = &mut (*avlt).nil as *mut avlnode;
    (*avlt).nil.right = &mut (*avlt).nil as *mut avlnode;
    (*avlt).nil.parent = &mut (*avlt).nil as *mut avlnode;
    (*avlt).nil.bf = 0;
    (*avlt).nil.data = ptr::null_mut();
    (*avlt).root.left = &mut (*avlt).nil as *mut avlnode;
    (*avlt).root.right = &mut (*avlt).nil as *mut avlnode;
    (*avlt).root.parent = &mut (*avlt).nil as *mut avlnode;
    (*avlt).root.bf = 0;
    (*avlt).root.data = ptr::null_mut();
    (*avlt).min = ptr::null_mut();
    avlt
}

use libc::free;
pub unsafe fn avl_destroy(avlt: *mut avltree) {
    if !avlt.is_null() {
        let left = (*avlt).root.left;
        destroy(avlt, left);
        free(avlt as *mut libc::c_void);
    }
}

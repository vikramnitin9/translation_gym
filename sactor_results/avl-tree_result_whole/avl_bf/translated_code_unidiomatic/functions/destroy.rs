use libc;
pub unsafe fn destroy(avlt: *mut avltree, n: *mut avlnode) {
    if n != &mut (*avlt).nil as *mut _ {
        destroy(avlt, (*n).left);
        destroy(avlt, (*n).right);
        if let Some(destroy_fn) = (*avlt).destroy {
            destroy_fn((*n).data);
        }
        libc::free(n as *mut libc::c_void);
    }
}

pub unsafe fn avl_find(avlt: *mut avltree, data: *mut libc::c_void) -> *mut avlnode {
    let mut p: *mut avlnode = (*avlt).root.left;
    while p != &mut (*avlt).nil {
        let cmp: libc::c_int = ((*avlt).compare.unwrap())(data, (*p).data);
        if cmp == 0 {
            return p;
        }
        p = if cmp < 0 { (*p).left } else { (*p).right };
    }
    std::ptr::null_mut()
}

pub unsafe fn check_height(avlt: *mut avltree, n: *mut avlnode) -> libc::c_int {
    unsafe fn check_height_inner(avlt: *mut avltree, n: *mut avlnode) -> libc::c_int {
        if n == (unsafe { &mut (*avlt).nil }) {
            return 0;
        }
        let lh = unsafe { check_height_inner(avlt, (*n).left) };
        if lh < 0 {
            return lh;
        }
        let rh = unsafe { check_height_inner(avlt, (*n).right) };
        if rh < 0 {
            return rh;
        }
        let cmp = rh - lh;
        if cmp < -1 || cmp > 1 || cmp != unsafe { (*n).bf as libc::c_int } {
            return -1;
        }
        1 + if lh > rh { lh } else { rh }
    }
    check_height_inner(avlt, n)
}

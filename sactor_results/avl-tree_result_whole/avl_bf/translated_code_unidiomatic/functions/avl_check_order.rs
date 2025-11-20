pub unsafe fn avl_check_order(
    avlt: *mut avltree,
    min: *const libc::c_void,
    max: *const libc::c_void,
) -> libc::c_int {
    extern "C" {
        fn check_order(
            avlt: *mut avltree,
            n: *mut avlnode,
            min: *const libc::c_void,
            max: *const libc::c_void,
        ) -> libc::c_int;
    }
    check_order(avlt, (*avlt).root.left, min, max)
}

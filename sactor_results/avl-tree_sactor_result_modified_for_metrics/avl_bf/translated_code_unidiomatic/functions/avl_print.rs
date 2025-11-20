pub unsafe fn avl_print(avlt: *mut avltree, print_func: unsafe extern "C" fn(*mut libc::c_void)) {
    extern "C" {
        fn printf(format: *const libc::c_char, ...) -> libc::c_int;
    }
    printf(b"\n--\n\0".as_ptr() as *const _);
    let root_left = (*avlt).root.left;
    print(avlt, root_left, print_func, 0, b"T\0".as_ptr() as *const _);
    let height = check_height(avlt, root_left);
    printf(b"\nheight = %d\n\0".as_ptr() as *const _, height);
}

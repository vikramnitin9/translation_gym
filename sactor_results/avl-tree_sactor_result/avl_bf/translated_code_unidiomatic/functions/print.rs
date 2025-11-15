pub unsafe fn print(
    avlt: *mut avltree,
    n: *mut avlnode,
    print_func: unsafe extern "C" fn(*mut libc::c_void),
    depth: libc::c_int,
    label: *const libc::c_char,
) {
    fn inner_print(
        avlt: *mut avltree,
        n: *mut avlnode,
        print_func: unsafe extern "C" fn(*mut libc::c_void),
        depth: libc::c_int,
        label: *const libc::c_char,
    ) {
        unsafe {
            if n != &mut (*avlt).nil as *mut avlnode {
                inner_print(
                    avlt,
                    (*n).right,
                    print_func,
                    depth + 1,
                    b"R\0" as *const _ as *const libc::c_char,
                );
                libc::printf(
                    b"%*s\0".as_ptr() as *const libc::c_char,
                    8 * depth,
                    b"\0".as_ptr() as *const libc::c_void,
                );
                if !label.is_null() {
                    libc::printf(b"%s: \0".as_ptr() as *const libc::c_char, label);
                }
                print_func((*n).data);
                libc::printf(
                    b" (%s%d)\n\0".as_ptr() as *const libc::c_char,
                    if (*n).bf >= 0 {
                        b"+\0".as_ptr() as *const libc::c_char
                    } else {
                        b"\0".as_ptr() as *const libc::c_char
                    },
                    (*n).bf as libc::c_int,
                );
                inner_print(
                    avlt,
                    (*n).left,
                    print_func,
                    depth + 1,
                    b"L\0" as *const _ as *const libc::c_char,
                );
            }
        }
    }
    inner_print(avlt, n, print_func, depth, label);
}

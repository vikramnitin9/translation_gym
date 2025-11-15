pub unsafe fn avl_check_height(avlt: *mut avltree) -> libc::c_int {
    let height = check_height(avlt, (*avlt).root.left);
    if height < 0 {
        0
    } else {
        1
    }
}

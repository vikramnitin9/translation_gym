use libc;
pub unsafe fn check_order(
    avlt: *mut avltree,
    n: *mut avlnode,
    min: *const libc::c_void,
    max: *const libc::c_void,
) -> libc::c_int {
    if n == &(*avlt).nil as *const _ as *mut _ {
        return 1;
    }
    let compare = (*avlt).compare.unwrap();
    if compare((*n).data, min) < 0 || compare((*n).data, max) > 0 {
        return 0;
    }
    check_order(avlt, (*n).left, min, (*n).data) & check_order(avlt, (*n).right, (*n).data, max)
}

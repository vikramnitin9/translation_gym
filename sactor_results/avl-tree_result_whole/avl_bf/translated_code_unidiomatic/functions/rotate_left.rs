pub unsafe fn rotate_left(avlt: *mut avltree, x: *mut avlnode) -> *mut avlnode {
    fn is_not_nil(avlt: *const avltree, node: *mut avlnode) -> bool {
        unsafe { node != &(*avlt).nil as *const _ as *mut _ }
    }
    let mut y: *mut avlnode = (*x).right;
    (*x).right = (*y).left;
    if is_not_nil(avlt, (*x).right) {
        (*(*x).right).parent = x;
    }
    (*y).parent = (*x).parent;
    if x == (*(*x).parent).left {
        (*(*x).parent).left = y;
    } else {
        (*(*x).parent).right = y;
    }
    (*y).left = x;
    (*x).parent = y;
    y
}

pub unsafe fn rotate_right(avlt: *mut avltree, x: *mut avlnode) -> *mut avlnode {
    let mut y: *mut avlnode = (*x).left;
    (*x).left = (*y).right;
    if (*x).left != &mut (*avlt).nil {
        (*(*x).left).parent = x;
    }
    (*y).parent = (*x).parent;
    if x == (*(*x).parent).left {
        (*(*x).parent).left = y;
    } else {
        (*(*x).parent).right = y;
    }
    (*y).right = x;
    (*x).parent = y;
    return y;
}

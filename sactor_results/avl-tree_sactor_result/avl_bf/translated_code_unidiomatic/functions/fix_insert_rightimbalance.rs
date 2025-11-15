use libc;
pub unsafe fn fix_insert_rightimbalance(avlt: *mut avltree, mut p: *mut avlnode) -> *mut avlnode {
    if (*(*p).right).bf == (*p).bf {
        p = rotate_left(avlt, p);
        (*p).bf = 0;
        (*(*p).left).bf = 0;
    } else {
        let oldbf = (*(*(*p).right).left).bf;
        rotate_right(avlt, (*p).right);
        p = rotate_left(avlt, p);
        (*p).bf = 0;
        if oldbf == -1 {
            (*(*p).left).bf = 0;
            (*(*p).right).bf = 1;
        } else if oldbf == 1 {
            (*(*p).left).bf = -1;
            (*(*p).right).bf = 0;
        } else if oldbf == 0 {
            (*(*p).left).bf = 0;
            (*(*p).right).bf = 0;
        }
    }
    p
}

pub unsafe fn fix_insert_leftimbalance(avlt: *mut avltree, mut p: *mut avlnode) -> *mut avlnode {
    if (*(*p).left).bf == (*p).bf {
        p = rotate_right(avlt, p);
        (*p).bf = 0;
        (*(*p).right).bf = 0;
    } else {
        let mut oldbf: libc::c_schar;
        oldbf = (*(*(*p).left).right).bf;
        rotate_left(avlt, (*p).left);
        p = rotate_right(avlt, p);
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
    return p;
}

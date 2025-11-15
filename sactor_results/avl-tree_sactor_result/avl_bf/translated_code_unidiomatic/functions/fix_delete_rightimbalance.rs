pub unsafe fn fix_delete_rightimbalance(avlt: *mut avltree, mut p: *mut avlnode) -> *mut avlnode {
    if (*(*p).right).bf == 1 {
        p = rotate_left(avlt, p);
        (*p).bf = 0;
        (*(*p).left).bf = 0;
    } else if (*(*p).right).bf == 0 {
        p = rotate_left(avlt, p);
        (*p).bf = -1;
        (*(*p).left).bf = 1;
    } else if (*(*p).right).bf == -1 {
        let oldbf = (*(*(*p).right).left).bf;
        rotate_right(avlt, (*p).right);
        p = rotate_left(avlt, p);
        (*p).bf = 0;
        match oldbf {
            -1 => {
                (*(*p).left).bf = 0;
                (*(*p).right).bf = 1;
            }
            1 => {
                (*(*p).left).bf = -1;
                (*(*p).right).bf = 0;
            }
            0 => {
                (*(*p).left).bf = 0;
                (*(*p).right).bf = 0;
            }
            _ => {}
        }
    }
    return p;
}

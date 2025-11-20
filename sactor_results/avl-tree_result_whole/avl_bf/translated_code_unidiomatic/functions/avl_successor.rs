pub unsafe fn avl_successor(avlt: *mut avltree, mut node: *mut avlnode) -> *mut avlnode {
    let mut p: *mut avlnode = (*node).right;
    if p != &mut (*avlt).nil as *mut avlnode {
        while (*p).left != &mut (*avlt).nil as *mut avlnode {
            p = (*p).left;
        }
    } else {
        p = (*node).parent;
        while node == (*p).right {
            node = p;
            p = (*p).parent;
        }
        if p == &mut (*avlt).root as *mut avlnode {
            p = std::ptr::null_mut();
        }
    }
    p
}

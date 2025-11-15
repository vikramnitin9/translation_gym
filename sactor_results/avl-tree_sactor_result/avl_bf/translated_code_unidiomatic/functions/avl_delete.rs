use libc;
pub unsafe fn avl_delete(
    avlt: *mut avltree,
    node: *mut avlnode,
    keep: libc::c_int,
) -> *mut libc::c_void {
    let mut current: *mut avlnode;
    let mut parent: *mut avlnode;
    let mut target: *mut avlnode;
    let mut data: *mut libc::c_void;
    data = (*node).data;
    if (*node).left == &mut (*avlt).nil || (*node).right == &mut (*avlt).nil {
        target = node;
        if (*avlt).min == target {
            (*avlt).min = avl_successor(avlt, target);
        }
    } else {
        target = avl_successor(avlt, node);
        (*node).data = (*target).data;
    }
    current = target;
    parent = (*current).parent;
    while current != (*avlt).root.left {
        if current == (*parent).left {
            if (*parent).bf == -1 {
                (*parent).bf = 0;
            } else if (*parent).bf == 0 {
                (*parent).bf = 1;
                break;
            } else if (*parent).bf == 1 {
                parent = fix_delete_rightimbalance(avlt, parent);
                if (*parent).bf == -1 {
                    break;
                }
            }
        } else {
            if (*parent).bf == 1 {
                (*parent).bf = 0;
            } else if (*parent).bf == 0 {
                (*parent).bf = -1;
                break;
            } else if (*parent).bf == -1 {
                parent = fix_delete_leftimbalance(avlt, parent);
                if (*parent).bf == 1 {
                    break;
                }
            }
        }
        current = parent;
        parent = (*current).parent;
    }
    let child: *mut avlnode = if (*target).left == &mut (*avlt).nil {
        (*target).right
    } else {
        (*target).left
    };
    if child != &mut (*avlt).nil {
        (*child).parent = (*target).parent;
    }
    if target == (*(*target).parent).left {
        (*(*target).parent).left = child;
    } else {
        (*(*target).parent).right = child;
    }
    libc::free(target as *mut libc::c_void);
    if keep == 0 {
        if let Some(destroy_fn) = (*avlt).destroy {
            destroy_fn(data);
        }
        data = std::ptr::null_mut();
    }
    data
}

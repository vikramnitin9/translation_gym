use libc::{c_void, malloc, size_t};
pub unsafe fn avl_insert(avlt: *mut avltree, data: *mut c_void) -> *mut avlnode {
    let mut current: *mut avlnode;
    let mut parent: *mut avlnode;
    if avlt.is_null() {
        return std::ptr::null_mut();
    }
    current = (*avlt).root.left;
    parent = &mut (*avlt).root;
    while current != &mut (*avlt).nil {
        let compare_fn = (*avlt).compare.unwrap();
        let cmp = compare_fn(data, (*current).data);
        parent = current;
        current = if cmp < 0 {
            (*current).left
        } else {
            (*current).right
        };
    }
    let new_node: *mut avlnode = malloc(std::mem::size_of::<avlnode>() as size_t) as *mut avlnode;
    if new_node.is_null() {
        return std::ptr::null_mut();
    }
    current = new_node;
    (*current).left = &mut (*avlt).nil;
    (*current).right = &mut (*avlt).nil;
    (*current).parent = parent;
    (*current).bf = 0;
    (*current).data = data;
    if parent == &mut (*avlt).root || (*avlt).compare.unwrap()(data, (*parent).data) < 0 {
        (*parent).left = current;
    } else {
        (*parent).right = current;
    }
    if (*avlt).min.is_null() || (*avlt).compare.unwrap()((*current).data, (*(*avlt).min).data) < 0 {
        (*avlt).min = current;
    }
    while current != (*avlt).root.left {
        if current == (*parent).left {
            match (*parent).bf {
                1 => {
                    (*parent).bf = 0;
                    break;
                }
                0 => {
                    (*parent).bf = -1;
                }
                -1 => {
                    fix_insert_leftimbalance(avlt, parent);
                    break;
                }
                _ => {}
            }
        } else {
            match (*parent).bf {
                -1 => {
                    (*parent).bf = 0;
                    break;
                }
                0 => {
                    (*parent).bf = 1;
                }
                1 => {
                    fix_insert_rightimbalance(avlt, parent);
                    break;
                }
                _ => {}
            }
        }
        current = parent;
        parent = (*current).parent;
    }
    new_node
}

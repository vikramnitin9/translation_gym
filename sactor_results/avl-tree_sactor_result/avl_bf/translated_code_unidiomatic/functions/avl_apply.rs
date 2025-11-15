pub unsafe fn avl_apply(
    avlt: *mut avltree,
    node: *mut avlnode,
    func: Option<unsafe extern "C" fn(*mut libc::c_void, *mut libc::c_void) -> libc::c_int>,
    cookie: *mut libc::c_void,
    order: &AvlTraversal,
) -> libc::c_int {
    if node != &mut (*avlt).nil {
        let mut err: libc::c_int;
        match order {
            AvlTraversal::Preorder => {
                err = func.expect("Non-null function pointer")(node.as_ref().unwrap().data, cookie);
                if err != 0 {
                    return err;
                }
            }
            _ => {}
        }
        err = avl_apply(avlt, (*node).left, func, cookie, order);
        if err != 0 {
            return err;
        }
        match order {
            AvlTraversal::Inorder => {
                err = func.expect("Non-null function pointer")(node.as_ref().unwrap().data, cookie);
                if err != 0 {
                    return err;
                }
            }
            _ => {}
        }
        err = avl_apply(avlt, (*node).right, func, cookie, order);
        if err != 0 {
            return err;
        }
        match order {
            AvlTraversal::Postorder => {
                err = func.expect("Non-null function pointer")(node.as_ref().unwrap().data, cookie);
                if err != 0 {
                    return err;
                }
            }
            _ => {}
        }
    }
    0
}

use libc::c_void;
use libc::free;
use libc::malloc;
use libc::size_t;
use std::ptr;
#[derive(Copy, Clone, Debug)]
#[repr(C)]
pub struct avlnode {
    pub left: *mut avlnode,
    pub right: *mut avlnode,
    pub parent: *mut avlnode,
    pub bf: libc::c_char,
    pub data: *mut libc::c_void,
}
#[derive(Copy, Clone, Debug)]
#[repr(C)]
pub struct avltree {
    pub compare:
        Option<unsafe extern "C" fn(*const libc::c_void, *const libc::c_void) -> libc::c_int>,
    pub print: Option<unsafe extern "C" fn(*mut libc::c_void) -> ()>,
    pub destroy: Option<unsafe extern "C" fn(*mut libc::c_void) -> ()>,
    pub root: avlnode,
    pub nil: avlnode,
    pub min: *mut avlnode,
}
#[repr(C)]
enum AvlTraversal {
    Preorder,
    Inorder,
    Postorder,
}
impl AvlTraversal {
    fn from_c_int(value: libc::c_int) -> Option<Self> {
        match value {
            0 => Some(AvlTraversal::Preorder),
            1 => Some(AvlTraversal::Inorder),
            2 => Some(AvlTraversal::Postorder),
            _ => None,
        }
    }
    fn as_c_int(&self) -> libc::c_int {
        match self {
            AvlTraversal::Preorder => 0,
            AvlTraversal::Inorder => 1,
            AvlTraversal::Postorder => 2,
        }
    }
}
pub unsafe fn avl_create(
    compare_func: Option<
        unsafe extern "C" fn(*const libc::c_void, *const libc::c_void) -> libc::c_int,
    >,
    destroy_func: Option<unsafe extern "C" fn(*mut libc::c_void) -> ()>,
) -> *mut avltree {
    let avlt = libc::malloc(std::mem::size_of::<avltree>()) as *mut avltree;
    if avlt.is_null() {
        return ptr::null_mut();
    }
    (*avlt).compare = compare_func;
    (*avlt).destroy = destroy_func;
    (*avlt).nil.left = &mut (*avlt).nil as *mut avlnode;
    (*avlt).nil.right = &mut (*avlt).nil as *mut avlnode;
    (*avlt).nil.parent = &mut (*avlt).nil as *mut avlnode;
    (*avlt).nil.bf = 0;
    (*avlt).nil.data = ptr::null_mut();
    (*avlt).root.left = &mut (*avlt).nil as *mut avlnode;
    (*avlt).root.right = &mut (*avlt).nil as *mut avlnode;
    (*avlt).root.parent = &mut (*avlt).nil as *mut avlnode;
    (*avlt).root.bf = 0;
    (*avlt).root.data = ptr::null_mut();
    (*avlt).min = ptr::null_mut();
    avlt
}
pub unsafe fn avl_destroy(avlt: *mut avltree) {
    if !avlt.is_null() {
        let left = (*avlt).root.left;
        destroy(avlt, left);
        free(avlt as *mut libc::c_void);
    }
}
pub unsafe fn avl_find(avlt: *mut avltree, data: *mut libc::c_void) -> *mut avlnode {
    let mut p: *mut avlnode = (*avlt).root.left;
    while p != &mut (*avlt).nil {
        let cmp: libc::c_int = ((*avlt).compare.unwrap())(data, (*p).data);
        if cmp == 0 {
            return p;
        }
        p = if cmp < 0 { (*p).left } else { (*p).right };
    }
    std::ptr::null_mut()
}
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
pub unsafe fn avl_apply(
    avlt: *mut avltree,
    node: *mut avlnode,
    func: Option<unsafe extern "C" fn(*mut libc::c_void, *mut libc::c_void) -> libc::c_int>,
    cookie: *mut libc::c_void,
    order: &AvlTraversal,
) -> libc::c_int {
    if node != &mut (*avlt).nil {
        let mut err: libc::c_int;
        if let AvlTraversal::Preorder = order {
            err = func.expect("Non-null function pointer")(node.as_ref().unwrap().data, cookie);
            if err != 0 {
                return err;
            }
        }
        err = avl_apply(avlt, (*node).left, func, cookie, order);
        if err != 0 {
            return err;
        }
        if let AvlTraversal::Inorder = order {
            err = func.expect("Non-null function pointer")(node.as_ref().unwrap().data, cookie);
            if err != 0 {
                return err;
            }
        }
        err = avl_apply(avlt, (*node).right, func, cookie, order);
        if err != 0 {
            return err;
        }
        if let AvlTraversal::Postorder = order {
            err = func.expect("Non-null function pointer")(node.as_ref().unwrap().data, cookie);
            if err != 0 {
                return err;
            }
        }
    }
    0
}
pub unsafe fn avl_print(avlt: *mut avltree, print_func: unsafe extern "C" fn(*mut libc::c_void)) {
    extern "C" {
        fn printf(format: *const libc::c_char, ...) -> libc::c_int;
    }
    printf(b"\n--\n\0".as_ptr() as *const _);
    let root_left = (*avlt).root.left;
    print(avlt, root_left, print_func, 0, b"T\0".as_ptr() as *const _);
    let height = check_height(avlt, root_left);
    printf(b"\nheight = %d\n\0".as_ptr() as *const _, height);
}
pub unsafe fn avl_check_order(
    avlt: *mut avltree,
    min: *const libc::c_void,
    max: *const libc::c_void,
) -> libc::c_int {
    extern "C" {
        fn check_order(
            avlt: *mut avltree,
            n: *mut avlnode,
            min: *const libc::c_void,
            max: *const libc::c_void,
        ) -> libc::c_int;
    }
    check_order(avlt, (*avlt).root.left, min, max)
}
pub unsafe fn avl_check_height(avlt: *mut avltree) -> libc::c_int {
    let height = check_height(avlt, (*avlt).root.left);
    if height < 0 {
        0
    } else {
        1
    }
}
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
pub unsafe fn avl_delete(
    avlt: *mut avltree,
    node: *mut avlnode,
    keep: libc::c_int,
) -> *mut libc::c_void {
    let mut current: *mut avlnode;
    let mut parent: *mut avlnode;
    let target: *mut avlnode;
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
        } else if (*parent).bf == 1 {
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
pub unsafe fn rotate_left(avlt: *mut avltree, x: *mut avlnode) -> *mut avlnode {
    fn is_not_nil(avlt: *const avltree, node: *mut avlnode) -> bool {
        unsafe { node != &(*avlt).nil as *const _ as *mut _ }
    }
    let y: *mut avlnode = (*x).right;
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
pub unsafe fn rotate_right(avlt: *mut avltree, x: *mut avlnode) -> *mut avlnode {
    let y: *mut avlnode = (*x).left;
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
    y
}
pub unsafe fn fix_insert_leftimbalance(avlt: *mut avltree, mut p: *mut avlnode) -> *mut avlnode {
    if (*(*p).left).bf == (*p).bf {
        p = rotate_right(avlt, p);
        (*p).bf = 0;
        (*(*p).right).bf = 0;
    } else {
        
        let oldbf: libc::c_char = (*(*(*p).left).right).bf;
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
    p
}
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
pub unsafe fn fix_delete_leftimbalance(avlt: *mut avltree, mut p: *mut avlnode) -> *mut avlnode {
    if (*(*p).left).bf == -1 {
        p = rotate_right(avlt, p);
        (*p).bf = 0;
        (*(*p).right).bf = 0;
    } else if (*(*p).left).bf == 0 {
        p = rotate_right(avlt, p);
        (*p).bf = 1;
        (*(*p).right).bf = -1;
    } else if (*(*p).left).bf == 1 {
        let oldbf = (*(*(*p).left).right).bf;
        rotate_left(avlt, (*p).left);
        p = rotate_right(avlt, p);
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
    p
}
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
    p
}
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
pub unsafe fn check_height(avlt: *mut avltree, n: *mut avlnode) -> libc::c_int {
    unsafe fn check_height_inner(avlt: *mut avltree, n: *mut avlnode) -> libc::c_int {
        if n == (unsafe { &mut (*avlt).nil }) {
            return 0;
        }
        let lh = unsafe { check_height_inner(avlt, (*n).left) };
        if lh < 0 {
            return lh;
        }
        let rh = unsafe { check_height_inner(avlt, (*n).right) };
        if rh < 0 {
            return rh;
        }
        let cmp = rh - lh;
        if !(-1..=1).contains(&cmp) || cmp != unsafe { (*n).bf as libc::c_int } {
            return -1;
        }
        1 + if lh > rh { lh } else { rh }
    }
    check_height_inner(avlt, n)
}
pub unsafe fn print(
    avlt: *mut avltree,
    n: *mut avlnode,
    print_func: unsafe extern "C" fn(*mut libc::c_void),
    depth: libc::c_int,
    label: *const libc::c_char,
) {
    fn inner_print(
        avlt: *mut avltree,
        n: *mut avlnode,
        print_func: unsafe extern "C" fn(*mut libc::c_void),
        depth: libc::c_int,
        label: *const libc::c_char,
    ) {
        unsafe {
            if n != &mut (*avlt).nil as *mut avlnode {
                inner_print(
                    avlt,
                    (*n).right,
                    print_func,
                    depth + 1,
                    b"R\0" as *const _ as *const libc::c_char,
                );
                libc::printf(
                    b"%*s\0".as_ptr() as *const libc::c_char,
                    8 * depth,
                    b"\0".as_ptr() as *const libc::c_void,
                );
                if !label.is_null() {
                    libc::printf(b"%s: \0".as_ptr() as *const libc::c_char, label);
                }
                print_func((*n).data);
                libc::printf(
                    b" (%s%d)\n\0".as_ptr() as *const libc::c_char,
                    if (*n).bf >= 0 {
                        b"+\0".as_ptr() as *const libc::c_char
                    } else {
                        b"\0".as_ptr() as *const libc::c_char
                    },
                    (*n).bf as libc::c_int,
                );
                inner_print(
                    avlt,
                    (*n).left,
                    print_func,
                    depth + 1,
                    b"L\0" as *const _ as *const libc::c_char,
                );
            }
        }
    }
    inner_print(avlt, n, print_func, depth, label);
}
pub unsafe fn destroy(avlt: *mut avltree, n: *mut avlnode) {
    if n != &mut (*avlt).nil as *mut _ {
        destroy(avlt, (*n).left);
        destroy(avlt, (*n).right);
        if let Some(destroy_fn) = (*avlt).destroy {
            destroy_fn((*n).data);
        }
        libc::free(n as *mut libc::c_void);
    }
}

use libc::{c_int, c_void};
use std::ptr;
pub unsafe fn compare_func(d1: *const c_void, d2: *const c_void) -> c_int {
    assert!(!d1.is_null());
    assert!(!d2.is_null());
    #[inline]
    unsafe fn as_mydata(ptr: *const c_void) -> *const mydata {
        ptr as *const mydata
    }
    let p1 = as_mydata(d1);
    let p2 = as_mydata(d2);
    let key1 = (*p1).key;
    let key2 = (*p2).key;
    if key1 == key2 {
        0
    } else if key1 > key2 {
        1
    } else {
        -1
    }
}

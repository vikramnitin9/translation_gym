use libc::{c_int, c_void};
use std::ptr;
pub unsafe fn print_func(d: *mut c_void) {
    assert!(!d.is_null());
    unsafe fn print_key(p: *const mydata) {
        let key = (*p).key;
        libc::printf("%d\0".as_ptr() as *const _, key);
    }
    let p: *const mydata = d as *const mydata;
    print_key(p);
}

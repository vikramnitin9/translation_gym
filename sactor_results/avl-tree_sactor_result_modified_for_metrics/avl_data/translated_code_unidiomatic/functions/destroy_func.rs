use libc::{c_void, free};
use std::assert;
use std::ptr;
pub unsafe fn destroy_func(d: *mut c_void) {
    assert!(!d.is_null());
    let p: *mut mydata = d as *mut mydata;
    free(p as *mut c_void);
}

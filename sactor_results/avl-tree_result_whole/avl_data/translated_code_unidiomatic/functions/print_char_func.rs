use std::assert;
use std::ffi::c_void;
use std::ptr;
pub unsafe fn print_char_func(d: *mut c_void) {
    assert!(!d.is_null());
    let p = d as *mut mydata;
    println!("{}", (*p).key & 127);
}

use std::ffi::c_void;
use std::mem;
use std::os::raw::c_int;
use std::ptr;
#[derive(Copy, Clone, Debug)]
pub struct MyData {
    pub key: i32,
}
pub fn compare_func_idiomatic(d1: &MyData, d2: &MyData) -> i32 {
    let key1 = d1.key;
    let key2 = d2.key;
    if key1 == key2 {
        0
    } else if key1 > key2 {
        1
    } else {
        -1
    }
}
fn compare_func(d1: *const c_void, d2: *const c_void) -> c_int {
    let d1 = unsafe { &*(d1 as *const MyData) };
    let d2 = unsafe { &*(d2 as *const MyData) };
    let result = compare_func_idiomatic(d1, d2);
    result as c_int
}

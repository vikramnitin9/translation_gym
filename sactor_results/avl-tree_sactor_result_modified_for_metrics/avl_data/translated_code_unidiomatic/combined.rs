use libc::c_int;
use libc::c_void;
use libc::free;
use std::assert;
#[derive(Copy, Clone, Debug)]
#[repr(C)]
pub struct mydata {
    pub key: libc::c_int,
}
pub unsafe fn makedata(key: libc::c_int) -> *mut mydata {
    let p: *mut mydata = libc::malloc(std::mem::size_of::<mydata>()) as *mut mydata;
    if !p.is_null() {
        (*p).key = key;
    }
    p
}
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
pub unsafe fn destroy_func(d: *mut c_void) {
    assert!(!d.is_null());
    let p: *mut mydata = d as *mut mydata;
    free(p as *mut c_void);
}
pub unsafe fn print_func(d: *mut c_void) {
    assert!(!d.is_null());
    unsafe fn print_key(p: *const mydata) {
        let key = (*p).key;
        libc::printf("%d\0".as_ptr() as *const _, key);
    }
    let p: *const mydata = d as *const mydata;
    print_key(p);
}
pub unsafe fn print_char_func(d: *mut c_void) {
    assert!(!d.is_null());
    let p = d as *mut mydata;
    println!("{}", (*p).key & 127);
}

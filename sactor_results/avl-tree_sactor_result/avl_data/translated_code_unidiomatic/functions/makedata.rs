use libc;
pub unsafe fn makedata(key: libc::c_int) -> *mut mydata {
    let p: *mut mydata = libc::malloc(std::mem::size_of::<mydata>()) as *mut mydata;
    if !p.is_null() {
        (*p).key = key;
    }
    p
}

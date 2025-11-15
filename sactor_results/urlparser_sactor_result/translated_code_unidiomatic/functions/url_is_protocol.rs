use libc::c_char;
use std::ffi::CStr;
use std::os::raw::c_int;
pub unsafe fn url_is_protocol(str: *const c_char) -> bool {
    if str.is_null() {
        return false;
    }
    let c_str: &CStr = CStr::from_ptr(str);
    if let Ok(rust_str) = c_str.to_str() {
        URL_SCHEMES.iter().any(|&scheme| scheme == rust_str)
    } else {
        false
    }
}

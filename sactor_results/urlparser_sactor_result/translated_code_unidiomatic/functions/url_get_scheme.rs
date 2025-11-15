use libc::{c_char, c_void, free, malloc, sscanf};
use std::ptr;
pub fn url_get_scheme(url: *const c_char) -> *mut c_char {
    unsafe {
        let protocol = malloc(32) as *mut c_char;
        if protocol.is_null() {
            return ptr::null_mut();
        }
        let format_str = "%[^://]\0".as_ptr() as *const c_char;
        sscanf(url, format_str, protocol);
        if url_is_protocol(protocol) {
            return protocol;
        }
        free(protocol as *mut c_void);
        ptr::null_mut()
    }
}

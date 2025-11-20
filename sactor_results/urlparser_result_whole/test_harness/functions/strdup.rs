use std::ffi::CStr;
use std::ffi::CString;
use std::os::raw::c_char;
pub fn strdup_idiomatic(input: &str) -> String {
    input.to_string()
}
fn strdup(str: *const c_char) -> *mut c_char {
    let c_str = unsafe { CStr::from_ptr(str) };
    let input = c_str.to_str().expect("Invalid UTF-8 string");
    let result = strdup_idiomatic(input);
    CString::new(result)
        .expect("CString::new failed")
        .into_raw()
}

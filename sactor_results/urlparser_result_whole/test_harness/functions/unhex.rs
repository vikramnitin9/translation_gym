use std::ffi::CStr;
use std::os::raw::c_char;
pub fn unhex_idiomatic(c: char) -> i32 {
    fn to_int(c: char, offset: char) -> i32 {
        (c as i32) - (offset as i32)
    }
    match c {
        '0'..='9' => to_int(c, '0'),
        'A'..='F' => to_int(c, 'A') + 10,
        'a'..='f' => to_int(c, 'a') + 10,
        _ => -1,
    }
}
fn unhex(s: *const c_char) -> i32 {
    let c_str = unsafe { CStr::from_ptr(s) };
    if let Ok(string) = c_str.to_str() {
        if let Some(c) = string.chars().next() {
            let result = unhex_idiomatic(c);
            return result;
        }
    }
    -1
}

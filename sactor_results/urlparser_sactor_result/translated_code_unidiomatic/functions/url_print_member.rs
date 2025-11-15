use libc::printf;
use std::os::raw::c_char;
pub unsafe fn url_print_member(label: *const c_char, value: *const c_char) {
    if value.is_null() {
        let format = b"    .%s: (NULL)\n\0".as_ptr() as *const c_char;
        printf(format, label);
    } else {
        let format = b"    .%s: \"%s\"\n\0".as_ptr() as *const c_char;
        printf(format, label, value);
    }
}

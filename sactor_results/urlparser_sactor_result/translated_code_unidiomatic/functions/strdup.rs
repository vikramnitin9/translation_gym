use libc::{c_char, malloc, strcpy, strlen};
pub unsafe fn strdup(str: *const c_char) -> *mut c_char {
    let n = strlen(str) + 1;
    let dup = malloc(n) as *mut c_char;
    if !dup.is_null() {
        strcpy(dup, str);
    }
    dup
}

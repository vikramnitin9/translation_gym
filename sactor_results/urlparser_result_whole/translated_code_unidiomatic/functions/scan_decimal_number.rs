use libc::c_char;
pub unsafe fn scan_decimal_number(start: *mut c_char) -> *mut c_char {
    unsafe fn is_digit(c: c_char) -> bool {
        c >= b'0' as c_char && c <= b'9' as c_char
    }
    let mut p = start;
    while is_digit(*p) {
        p = p.offset(1);
    }
    if p != start {
        p
    } else {
        std::ptr::null_mut()
    }
}

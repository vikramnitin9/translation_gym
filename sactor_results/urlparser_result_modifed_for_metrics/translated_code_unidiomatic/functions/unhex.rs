use libc::c_char;
pub unsafe fn unhex(s: *const c_char) -> i32 {
    fn to_int(c: c_char, offset: c_char) -> i32 {
        (c as i32) - (offset as i32)
    }
    if *s >= b'0' as c_char && *s <= b'9' as c_char {
        return to_int(*s, b'0' as c_char);
    }
    if *s >= b'A' as c_char && *s <= b'F' as c_char {
        return to_int(*s, b'A' as c_char) + 10;
    }
    if *s >= b'a' as c_char && *s <= b'f' as c_char {
        return to_int(*s, b'a' as c_char) + 10;
    }
    -1
}

pub unsafe fn scan_part(
    start: *mut libc::c_char,
    category: Category,
    delimiter1: libc::c_char,
    delimiter2: libc::c_char,
) -> *mut libc::c_char {
    let mut p = start;
    while !(*p == '\0' as libc::c_char || *p == delimiter1 || *p == delimiter2) {
        let index = *p as u8 as usize;
        if CHAR_CAT[index] & (category as u16) != 0 {
            p = p.add(1);
        } else {
            return std::ptr::null_mut();
        }
    }
    return p;
}

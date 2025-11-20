use libc::strcmp;
pub fn url_is_ssh(str: *const libc::c_char) -> bool {
    unsafe {
        if strcmp(str, b"ssh\0".as_ptr() as *const libc::c_char) == 0
            || strcmp(str, b"git\0".as_ptr() as *const libc::c_char) == 0
        {
            return true;
        }
    }
    false
}

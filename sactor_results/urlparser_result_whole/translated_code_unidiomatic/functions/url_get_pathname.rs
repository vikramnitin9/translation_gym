use libc::c_char;
pub unsafe fn url_get_pathname(url: *const c_char) -> *mut c_char {
    unsafe fn inner(url: *const c_char) -> *mut c_char {
        let data = url_parse(url);
        let out = if !data.is_null() && !(*data).path.is_null() {
            strdup((*data).path)
        } else {
            std::ptr::null_mut()
        };
        url_free(data);
        out
    }
    inner(url)
}

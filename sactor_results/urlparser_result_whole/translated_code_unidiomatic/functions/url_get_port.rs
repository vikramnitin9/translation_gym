use libc::c_char;
pub unsafe fn url_get_port(url: *const c_char) -> *mut c_char {
    loop {
        let data = url_parse(url);
        let out = if !data.is_null() && !(*data).port.is_null() {
            strdup((*data).port)
        } else {
            std::ptr::null_mut()
        };
        url_free(data);
        break out;
    }
}

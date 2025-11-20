use libc::c_char;
pub unsafe fn url_get_hostname(url: *const c_char) -> *mut c_char {
    let data = url_parse(url);
    let out = if !data.is_null() && !(*data).host.is_null() {
        strdup((*data).host)
    } else {
        std::ptr::null_mut()
    };
    url_free(data);
    out
}

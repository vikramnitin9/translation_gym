use libc::c_char;
pub unsafe fn url_get_userinfo(url: *const c_char) -> *mut c_char {
    loop {
        let data: *mut url_data = url_parse(url);
        let out: *mut c_char = if !data.is_null() && !(*data).userinfo.is_null() {
            strdup((*data).userinfo)
        } else {
            std::ptr::null_mut()
        };
        url_free(data);
        return out;
    }
}

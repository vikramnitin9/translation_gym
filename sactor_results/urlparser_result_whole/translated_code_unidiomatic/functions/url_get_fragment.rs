use libc::c_char;
pub unsafe fn url_get_fragment(url: *const c_char) -> *mut c_char {
    #[allow(non_snake_case)]
    extern "C" {
        fn strdup(str: *const c_char) -> *mut c_char;
    }
    loop {
        let data = url_parse(url);
        let out = if !data.is_null() && !(*data).fragment.is_null() {
            strdup((*data).fragment)
        } else {
            std::ptr::null_mut()
        };
        url_free(data);
        return out;
    }
}

use libc::c_char;
pub unsafe fn url_get_host(url: *const c_char) -> *mut c_char {
    struct Helper;
    impl Helper {
        unsafe fn main_logic(url: *const c_char) -> *mut c_char {
            extern "C" {
                fn strdup(str: *const c_char) -> *mut c_char;
                fn url_free(data: *mut url_data);
                fn url_parse(url: *const c_char) -> *mut url_data;
            }
            let data = url_parse(url);
            let out = if !data.is_null() && !(*data).host.is_null() {
                strdup((*data).host)
            } else {
                std::ptr::null_mut()
            };
            url_free(data);
            out
        }
    }
    Helper::main_logic(url)
}

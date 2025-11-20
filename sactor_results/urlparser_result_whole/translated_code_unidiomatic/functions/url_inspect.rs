use libc::c_char;
pub unsafe fn url_inspect(url: *const c_char) {
    fn inner_url_parse(url: *const c_char) -> *mut url_data {
        unsafe { url_parse(url) }
    }
    let parsed_data = inner_url_parse(url);
    url_data_inspect(parsed_data);
}

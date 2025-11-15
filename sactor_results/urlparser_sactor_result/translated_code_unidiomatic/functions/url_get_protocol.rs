pub unsafe fn url_get_protocol(url: *const libc::c_char) -> *mut libc::c_char {
    url_get_scheme(url)
}

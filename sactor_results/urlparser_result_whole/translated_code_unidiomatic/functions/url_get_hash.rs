use libc::c_char;
#[inline]
pub unsafe fn url_get_hash(url: *const c_char) -> *mut c_char {
    url_get_fragment(url)
}

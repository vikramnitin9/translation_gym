use libc::{c_char, strcmp};
pub unsafe fn url_get_query_value(url: *const url_data, key: *const c_char) -> *const c_char {
    if (*url).query.is_null() {
        return std::ptr::null();
    }
    let mut kv = (*url).query;
    while !(*kv).key.is_null() {
        if strcmp((*kv).key, key) == 0 {
            return (*kv).value;
        }
        kv = kv.offset(1);
    }
    std::ptr::null()
}

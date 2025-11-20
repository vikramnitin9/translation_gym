use libc::{c_void, free};
#[no_mangle]
pub unsafe fn url_free(data: *mut url_data) {
    if data.is_null() {
        return;
    }
    free((*data).whole_url as *mut c_void);
    free((*data).query as *mut c_void);
    free(data as *mut c_void);
}

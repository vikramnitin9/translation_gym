use libc::{c_char, c_uint, c_void, calloc, fprintf, free, size_t};
use std::ptr;
pub unsafe fn parse_query_string(begin: *mut c_char, end: *mut c_char) -> *mut url_key_value {
    let mut elements: c_uint = 1;
    let mut p = begin;
    while p != end {
        if *p == b'&' as c_char || *p == b';' as c_char {
            elements += 1;
        }
        p = p.offset(1);
    }
    let kv: *mut url_key_value = calloc(
        (elements + 1) as size_t,
        std::mem::size_of::<url_key_value>(),
    ) as *mut url_key_value;
    if kv.is_null() {
        return ptr::null_mut();
    }
    p = begin;
    for element in 0..=elements {
        if p >= end {
            break;
        }
        let key = p;
        let kv_end = scan_part(p, Category::Query, b'&' as c_char, b';' as c_char);
        if kv_end.is_null() {
            let error_message = std::ffi::CString::new("ERROR %s Line %u! p=«%s»\n").unwrap();
            let error_file = std::ffi::CString::new("/tmp/expand_macro/url.c").unwrap();
            fprintf(stderr, error_message.as_ptr(), error_file.as_ptr(), 351, p);
            free(kv as *mut c_void);
            return ptr::null_mut();
        }
        *kv_end = b'\0' as c_char;
        let key_end = scan_part(p, Category::Query, b'=' as c_char, b'\0' as c_char);
        let has_value = *key_end == b'=' as c_char;
        *key_end = b'\0' as c_char;
        (*kv.add(element as usize)).key = decode_percent(key);
        if has_value {
            let value = key_end.offset(1);
            (*kv.add(element as usize)).value = decode_percent(value);
        } else {
            (*kv.add(element as usize)).value = key_end;
        }
        p = kv_end.offset(1);
    }
    kv
}

use libc::{c_char, calloc, fprintf, memmove, strlen, FILE};
use std::ptr;
pub unsafe fn url_parse(url: *const c_char) -> *mut url_data {
    let data = calloc(1, std::mem::size_of::<url_data>()) as *mut url_data;
    if data.is_null() {
        return ptr::null_mut();
    }
    let mut p = strdup(url);
    if p.is_null() {
        fprintf_error(388, p);
        goto_error(data);
    }
    (*data).whole_url = p;
    let p_end = p.add(strlen(p));
    let protocol_end = scan_part(p, Category::Scheme, b':' as c_char, b'\0' as c_char);
    if protocol_end.is_null() || *protocol_end == b'\0' as c_char {
        fprintf_error(395, p);
        goto_error(data);
    }
    *protocol_end = b'\0' as c_char;
    (*data).protocol = p;
    let is_ssh = url_is_ssh((*data).protocol);
    p = protocol_end.add(1);
    if p >= p_end || *p != b'/' as c_char {
        fprintf_error(403, p);
        goto_error(data);
    }
    p = p.add(1);
    if p >= p_end || *p != b'/' as c_char {
        fprintf_error(407, p);
        goto_error(data);
    }
    let second_slash = p;
    p = p.add(1);
    if p >= p_end {
        fprintf_error(413, p);
        goto_error(data);
    }
    let userinfo_end = scan_part(p, Category::Userinfo, b'@' as c_char, b'\0' as c_char);
    if !userinfo_end.is_null() && *userinfo_end == b'@' as c_char {
        *userinfo_end = b'\0' as c_char;
        (*data).userinfo = p;
        p = userinfo_end.add(1);
    }
    if p >= p_end {
        fprintf_error(423, p);
        goto_error(data);
    }
    let hostname_end: *mut c_char;
    if *p == b'[' as c_char {
        p = p.add(1);
        hostname_end = scan_part(p, Category::IPv6Char, b']' as c_char, b'\0' as c_char);
        if hostname_end.is_null() {
            fprintf_error(432, p);
            goto_error(data);
        }
        *hostname_end = b'\0' as c_char;
        (*data).host = p;
        let mut hostname_end = hostname_end.add(1);
        if hostname_end < p_end && !is_ssh && *hostname_end == b':' as c_char {
            let port_end = scan_decimal_number(hostname_end.add(1));
            if !port_end.is_null() {
                (*data).port = hostname_end.add(1);
                p = port_end;
            } else {
                fprintf_error(445, p);
                goto_error(data);
            }
        } else {
            p = hostname_end;
        }
    } else {
        fn combine_categories(cat1: Category, cat2: Category) -> Category {
            unsafe { std::mem::transmute(cat1 as u32 | cat2 as u32) }
        }
        hostname_end = scan_part(
            p,
            combine_categories(Category::Unreserved, Category::SubDelim),
            b':' as c_char,
            b'/' as c_char,
        );
        if hostname_end.is_null() {
            fprintf_error(453, p);
            goto_error(data);
        }
        (*data).host = p;
        if !is_ssh && *hostname_end == b':' as c_char {
            *hostname_end = b'\0' as c_char;
            let port_end = scan_decimal_number(hostname_end.add(1));
            if !port_end.is_null() {
                (*data).port = hostname_end.add(1);
                p = port_end;
            } else {
                fprintf_error(465, p);
                goto_error(data);
            }
        } else {
            p = hostname_end;
        }
    }
    memmove(
        second_slash as *mut libc::c_void,
        second_slash.add(1) as *const libc::c_void,
        p.offset_from(second_slash) as usize,
    );
    if !(*data).userinfo.is_null() {
        (*data).userinfo = (*data).userinfo.sub(1);
    }
    (*data).host = (*data).host.sub(1);
    if !(*data).port.is_null() {
        (*data).port = (*data).port.sub(1);
    }
    *p.sub(1) = b'\0' as c_char;
    if is_ssh && *p == b':' as c_char {
        p = p.add(1);
    }
    let path_end = scan_part(p, Category::PCharSlash, b'?' as c_char, b'#' as c_char);
    if path_end.is_null() {
        fprintf_error(493, p);
        goto_error(data);
    }
    let has_query = *path_end == b'?' as c_char;
    let has_fragment = *path_end == b'#' as c_char;
    *path_end = b'\0' as c_char;
    (*data).path = decode_percent(p);
    p = path_end.add(1);
    if has_query {
        let query_end = scan_part(p, Category::Query, b'#' as c_char, b'\0' as c_char);
        if !query_end.is_null() {
            let has_fragment = *query_end == b'#' as c_char;
            *query_end = b'\0' as c_char;
            (*data).query = parse_query_string(p, query_end);
            if has_fragment {
                let fragment_end = scan_part(
                    query_end.add(1),
                    Category::Query,
                    b'\0' as c_char,
                    b'\0' as c_char,
                );
                if !fragment_end.is_null() {
                    (*data).fragment = decode_percent(query_end.add(1));
                } else {
                    fprintf_error(517, p);
                    goto_error(data);
                }
            }
        } else {
            fprintf_error(521, p);
            goto_error(data);
        }
    } else if has_fragment {
        let fragment_end = scan_part(p, Category::Query, b'\0' as c_char, b'\0' as c_char);
        if !fragment_end.is_null() {
            (*data).fragment = decode_percent(p);
        } else {
            fprintf_error(530, p);
            goto_error(data);
        }
    }
    return data;
    unsafe fn goto_error(data: *mut url_data) -> ! {
        url_free(data);
        std::process::abort();
    }
    unsafe fn fprintf_error(line: u32, p: *mut c_char) {
        fprintf(
            stderr,
            b"ERROR %s Line %u! p=<%s>\n\0".as_ptr() as *const c_char,
            "/tmp/expand_macro/url.c\0".as_ptr() as *const c_char,
            line,
            p,
        );
    }
}

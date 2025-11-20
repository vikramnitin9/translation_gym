pub unsafe fn url_data_inspect(data: *const url_data) {
    extern "C" {
        fn printf(format: *const libc::c_char, ...) -> libc::c_int;
    }
    printf(b"#url =>\n\0".as_ptr() as *const libc::c_char);
    url_print_member(
        b"protocol\0".as_ptr() as *const libc::c_char,
        (*data).protocol,
    );
    url_print_member(b"host\0".as_ptr() as *const libc::c_char, (*data).host);
    url_print_member(
        b"userinfo\0".as_ptr() as *const libc::c_char,
        (*data).userinfo,
    );
    url_print_member(b"host\0".as_ptr() as *const libc::c_char, (*data).host);
    url_print_member(b"port\0".as_ptr() as *const libc::c_char, (*data).port);
    url_print_member(b"path\0".as_ptr() as *const libc::c_char, (*data).path);
    if !(*data).query.is_null() {
        let mut nr = 0;
        while !(*(*data).query.add(nr)).key.is_null() {
            printf(
                b"    .query[%u]: \"%s\" -> \0".as_ptr() as *const libc::c_char,
                nr,
                (*(*data).query.add(nr)).key,
            );
            if !(*(*data).query.add(nr)).value.is_null() {
                printf(
                    b"\"%s\"\n\0".as_ptr() as *const libc::c_char,
                    (*(*data).query.add(nr)).value,
                );
            } else {
                printf(b"(NULL)\n\0".as_ptr() as *const libc::c_char);
            }
            nr += 1;
        }
    }
    url_print_member(
        b"fragment\0".as_ptr() as *const libc::c_char,
        (*data).fragment,
    );
}

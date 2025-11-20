use libc::c_char;
use libc::c_uint;
use libc::c_void;
use libc::calloc;
use libc::fprintf;
use libc::free;
use libc::malloc;
use libc::memmove;
use libc::printf;
use libc::size_t;
use libc::sscanf;
use libc::strcmp;
use libc::strcpy;
use libc::strlen;
use std::ffi::CStr;
use std::ptr;
#[derive(Copy, Clone, Debug)]
#[repr(C)]
pub struct url_data {
    pub whole_url: *mut libc::c_char,
    pub protocol: *const libc::c_char,
    pub userinfo: *const libc::c_char,
    pub host: *const libc::c_char,
    pub port: *const libc::c_char,
    pub path: *const libc::c_char,
    pub query: *const url_key_value,
    pub fragment: *const libc::c_char,
}
#[derive(Copy, Clone, Debug)]
#[repr(C)]
pub struct url_key_value {
    pub key: *const libc::c_char,
    pub value: *const libc::c_char,
}
static CHAR_CAT: [u16; 256] = [
    0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000,
    0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000,
    0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x0d8, 0x000, 0x004, 0x0d8, 0x0d0, 0x0d8,
    0x0d8, 0x0d8, 0x0d8, 0x0d8, 0x0d9, 0x0d8, 0x0d3, 0x0d3, 0x054, 0x1ff, 0x1ff, 0x1ff, 0x1ff,
    0x1ff, 0x1ff, 0x1ff, 0x1ff, 0x1ff, 0x1ff, 0x1d4, 0x0d8, 0x000, 0x0d8, 0x000, 0x044, 0x054,
    0x1ff, 0x1ff, 0x1ff, 0x1ff, 0x1ff, 0x1ff, 0x0df, 0x0df, 0x0df, 0x0df, 0x0df, 0x0df, 0x0df,
    0x0df, 0x0df, 0x0df, 0x0df, 0x0df, 0x0df, 0x0df, 0x0df, 0x0df, 0x0df, 0x0df, 0x0df, 0x0df,
    0x004, 0x000, 0x004, 0x000, 0x0d2, 0x000, 0x1ff, 0x1ff, 0x1ff, 0x1ff, 0x1ff, 0x1ff, 0x0df,
    0x0df, 0x0df, 0x0df, 0x0df, 0x0df, 0x0df, 0x0df, 0x0df, 0x0df, 0x0df, 0x0df, 0x0df, 0x0df,
    0x0df, 0x0df, 0x0df, 0x0df, 0x0df, 0x0df, 0x000, 0x000, 0x000, 0x0d2, 0x000, 0x000, 0x000,
    0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000,
    0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000,
    0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000,
    0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000,
    0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000,
    0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000,
    0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000,
    0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000,
    0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000,
    0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000, 0x000,
];
static URL_SCHEMES: [&str; 177] = [
    "aaa",
    "aaas",
    "about",
    "acap",
    "acct",
    "adiumxtra",
    "afp",
    "afs",
    "aim",
    "apt",
    "attachment",
    "aw",
    "beshare",
    "bitcoin",
    "bolo",
    "callto",
    "cap",
    "chrome",
    "crome-extension",
    "com-evenbrite-attendee",
    "cid",
    "coap",
    "coaps",
    "content",
    "crid",
    "cvs",
    "data",
    "dav",
    "dict",
    "lna-playsingle",
    "dln-playcontainer",
    "dns",
    "dtn",
    "dvb",
    "ed2k",
    "facetime",
    "fax",
    "feed",
    "file",
    "finger",
    "fish",
    "ftp",
    "geo",
    "gg",
    "git",
    "gizmoproject",
    "go",
    "gopher",
    "gtalk",
    "h323",
    "hcp",
    "http",
    "https",
    "iax",
    "icap",
    "icon",
    "im",
    "imap",
    "info",
    "ipn",
    "ipp",
    "irc",
    "irc6",
    "ircs",
    "iris",
    "iris.beep",
    "iris.xpc",
    "iris.xpcs",
    "iris.lws",
    "itms",
    "jabber",
    "jar",
    "jms",
    "keyparc",
    "lastfm",
    "ldap",
    "ldaps",
    "magnet",
    "mailserver",
    "mailto",
    "maps",
    "market",
    "message",
    "mid",
    "mms",
    "modem",
    "ms-help",
    "mssettings-power",
    "msnim",
    "msrp",
    "msrps",
    "mtqp",
    "mumble",
    "mupdate",
    "mvn",
    "news",
    "nfs",
    "ni",
    "nih",
    "nntp",
    "notes",
    "oid",
    "paquelocktoken",
    "pack",
    "palm",
    "paparazzi",
    "pkcs11",
    "platform",
    "pop",
    "pres",
    "prospero",
    "proxy",
    "psyc",
    "query",
    "reload",
    "res",
    "resource",
    "rmi",
    "rsync",
    "rtmp",
    "rtsp",
    "secondlife",
    "service",
    "session",
    "sftp",
    "sgn",
    "shttp",
    "sieve",
    "sip",
    "sips",
    "skype",
    "smb",
    "sms",
    "snews",
    "snmp",
    "soap.beep",
    "soap.beeps",
    "soldat",
    "spotify",
    "ssh",
    "steam",
    "svn",
    "tag",
    "teamspeak",
    "tel",
    "telnet",
    "tftp",
    "things",
    "thismessage",
    "tn3270",
    "tip",
    "tv",
    "udp",
    "unreal",
    "urn",
    "ut2004",
    "vemmi",
    "ventrilo",
    "videotex",
    "view-source",
    "wais",
    "webcal",
    "ws",
    "wss",
    "wtai",
    "wyciwyg",
    "xcon",
    "xcon-userid",
    "xfire",
    "xmlrpc.beep",
    "xmlrpc.beeps",
    "xmpp",
    "xri",
    "ymsgr",
    "javascript",
    "jdbc",
    "doi",
];
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Category {
    Scheme = 0x01,
    Unreserved = 0x02,
    GenDelim = 0x04,
    SubDelim = 0x08,
    PCharSlash = 0x10,
    HexDigit = 0x20,
    Query = 0x40,
    Userinfo = 0x80,
    IPv6Char = 0x100,
}
const Fragment: u32 = Category::Query as u32;
extern "C" {
    static mut stderr: *mut libc::FILE;
}
pub unsafe fn url_get_protocol(url: *const libc::c_char) -> *mut libc::c_char {
    url_get_scheme(url)
}
#[inline]
pub unsafe fn url_get_hash(url: *const c_char) -> *mut c_char {
    url_get_fragment(url)
}
pub unsafe fn strdup(str: *const c_char) -> *mut c_char {
    let n = strlen(str) + 1;
    let dup = malloc(n) as *mut c_char;
    if !dup.is_null() {
        strcpy(dup, str);
    }
    dup
}
pub unsafe fn unhex(s: *const c_char) -> i32 {
    fn to_int(c: c_char, offset: c_char) -> i32 {
        (c as i32) - (offset as i32)
    }
    if *s >= b'0' as c_char && *s <= b'9' as c_char {
        return to_int(*s, b'0' as c_char);
    }
    if *s >= b'A' as c_char && *s <= b'F' as c_char {
        return to_int(*s, b'A' as c_char) + 10;
    }
    if *s >= b'a' as c_char && *s <= b'f' as c_char {
        return to_int(*s, b'a' as c_char) + 10;
    }
    -1
}
pub unsafe fn decode_percent(s: *mut c_char) -> *mut c_char {
    extern "C" {
        fn unhex(s: *const c_char) -> i32;
    }
    let mut in_ptr = s;
    let mut out_ptr = s;
    while *in_ptr != 0 {
        if *in_ptr == b'%' as c_char {
            in_ptr = in_ptr.offset(1);
            let high = unhex(in_ptr);
            if high < 0 || *in_ptr == 0 {
                return std::ptr::null_mut();
            }
            in_ptr = in_ptr.offset(1);
            let low = unhex(in_ptr);
            if low < 0 || *in_ptr == 0 {
                return std::ptr::null_mut();
            }
            *out_ptr = (high * 16 + low) as c_char;
            out_ptr = out_ptr.offset(1);
            in_ptr = in_ptr.offset(1);
        } else {
            *out_ptr = *in_ptr;
            out_ptr = out_ptr.offset(1);
            in_ptr = in_ptr.offset(1);
        }
    }
    *out_ptr = 0;
    s
}
pub unsafe fn scan_part(
    start: *mut libc::c_char,
    category: Category,
    delimiter1: libc::c_char,
    delimiter2: libc::c_char,
) -> *mut libc::c_char {
    let mut p = start;
    while !(*p == '\0' as libc::c_char || *p == delimiter1 || *p == delimiter2) {
        let index = *p as u8 as usize;
        if CHAR_CAT[index] & (category as u16) != 0 {
            p = p.add(1);
        } else {
            return std::ptr::null_mut();
        }
    }
    p
}
pub unsafe fn scan_decimal_number(start: *mut c_char) -> *mut c_char {
    unsafe fn is_digit(c: c_char) -> bool {
        c >= b'0' as c_char && c <= b'9' as c_char
    }
    let mut p = start;
    while is_digit(*p) {
        p = p.offset(1);
    }
    if p != start {
        p
    } else {
        std::ptr::null_mut()
    }
}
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
        let hostname_end = hostname_end.add(1);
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
pub unsafe fn url_is_protocol(str: *const c_char) -> bool {
    if str.is_null() {
        return false;
    }
    let c_str: &CStr = CStr::from_ptr(str);
    if let Ok(rust_str) = c_str.to_str() {
        URL_SCHEMES.iter().any(|&scheme| scheme == rust_str)
    } else {
        false
    }
}
pub fn url_is_ssh(str: *const libc::c_char) -> bool {
    unsafe {
        if strcmp(str, b"ssh\0".as_ptr() as *const libc::c_char) == 0
            || strcmp(str, b"git\0".as_ptr() as *const libc::c_char) == 0
        {
            return true;
        }
    }
    false
}
pub fn url_get_scheme(url: *const c_char) -> *mut c_char {
    unsafe {
        let protocol = malloc(32) as *mut c_char;
        if protocol.is_null() {
            return ptr::null_mut();
        }
        let format_str = "%[^://]\0".as_ptr() as *const c_char;
        sscanf(url, format_str, protocol);
        if url_is_protocol(protocol) {
            return protocol;
        }
        free(protocol as *mut c_void);
        ptr::null_mut()
    }
}
pub unsafe fn url_get_userinfo(url: *const c_char) -> *mut c_char {
    loop {
        let data: *mut url_data = url_parse(url);
        let out: *mut c_char = if !data.is_null() && !(*data).userinfo.is_null() {
            strdup((*data).userinfo)
        } else {
            std::ptr::null_mut()
        };
        url_free(data);
        return out;
    }
}
pub unsafe fn url_get_hostname(url: *const c_char) -> *mut c_char {
    let data = url_parse(url);
    let out = if !data.is_null() && !(*data).host.is_null() {
        strdup((*data).host)
    } else {
        std::ptr::null_mut()
    };
    url_free(data);
    out
}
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
pub unsafe fn url_get_pathname(url: *const c_char) -> *mut c_char {
    unsafe fn inner(url: *const c_char) -> *mut c_char {
        let data = url_parse(url);
        let out = if !data.is_null() && !(*data).path.is_null() {
            strdup((*data).path)
        } else {
            std::ptr::null_mut()
        };
        url_free(data);
        out
    }
    inner(url)
}
pub unsafe fn url_get_path(url: *const c_char) -> *mut c_char {
    {
        extern "C" {
            fn strdup(str: *const c_char) -> *mut c_char;
        }
        let data = url_parse(url);
        let out = if !data.is_null() && !(*data).path.is_null() {
            strdup((*data).path)
        } else {
            std::ptr::null_mut()
        };
        url_free(data);
        out
    }
}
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
pub unsafe fn url_get_port(url: *const c_char) -> *mut c_char {
    loop {
        let data = url_parse(url);
        let out = if !data.is_null() && !(*data).port.is_null() {
            strdup((*data).port)
        } else {
            std::ptr::null_mut()
        };
        url_free(data);
        break out;
    }
}
pub unsafe fn url_inspect(url: *const c_char) {
    fn inner_url_parse(url: *const c_char) -> *mut url_data {
        unsafe { url_parse(url) }
    }
    let parsed_data = inner_url_parse(url);
    url_data_inspect(parsed_data);
}
pub unsafe fn url_print_member(label: *const c_char, value: *const c_char) {
    if value.is_null() {
        let format = b"    .%s: (NULL)\n\0".as_ptr() as *const c_char;
        printf(format, label);
    } else {
        let format = b"    .%s: \"%s\"\n\0".as_ptr() as *const c_char;
        printf(format, label, value);
    }
}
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
#[no_mangle]
pub unsafe fn url_free(data: *mut url_data) {
    if data.is_null() {
        return;
    }
    free((*data).whole_url as *mut c_void);
    free((*data).query as *mut c_void);
    free(data as *mut c_void);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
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

const FRAGMENT: u16 = Category::Query as u16;

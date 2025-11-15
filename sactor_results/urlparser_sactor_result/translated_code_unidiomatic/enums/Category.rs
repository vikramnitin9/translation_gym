#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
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

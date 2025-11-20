#[derive(Copy, Clone, Debug)]
#[repr(C)]
pub struct url_key_value {
    pub key: *const libc::c_char,
    pub value: *const libc::c_char,
}

use std::ffi::c_void;
use std::ptr;
#[derive(Copy, Clone, Debug)]
pub struct MyData {
    pub key: i32,
}
pub fn print_char_func_idiomatic(data: &MyData) {
    println!("{}", data.key & 127);
}
fn print_char_func(d: *mut c_void) {
    let my_data: &MyData;
    unsafe {
        my_data = &*(d as *mut MyData);
    }
    print_char_func_idiomatic(my_data);
}

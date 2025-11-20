use std::ffi::c_void;
#[derive(Copy, Clone, Debug)]
pub struct MyData {
    pub key: i32,
}
pub fn print_func_idiomatic(d: &MyData) {
    println!("{}", d.key);
}
fn print_func(d: *mut c_void) {
    let my_data = unsafe { &*(d as *mut MyData) };
    print_func_idiomatic(my_data);
}

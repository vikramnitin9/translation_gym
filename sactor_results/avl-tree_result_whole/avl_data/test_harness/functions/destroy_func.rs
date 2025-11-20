use std::ffi::c_void;
#[derive(Copy, Clone, Debug)]
pub struct MyData {
    pub key: i32,
}
pub fn destroy_func_idiomatic(data: Option<Box<MyData>>) {
    if let Some(_) = data {
    } else {
        panic!("Received a null pointer.");
    }
}
fn destroy_func(d: *mut c_void) {
    let data = if d.is_null() {
        None
    } else {
        Some(unsafe { Box::from_raw(d as *mut MyData) })
    };
    destroy_func_idiomatic(data);
}

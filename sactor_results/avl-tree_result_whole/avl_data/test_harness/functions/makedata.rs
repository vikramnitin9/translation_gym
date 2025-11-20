use libc;
#[derive(Copy, Clone, Debug)]
pub struct MyData {
    pub key: i32,
}
#[derive(Copy, Clone, Debug)]
#[repr(C)]
pub struct Cmydata {
    pub key: libc::c_int,
}
unsafe fn mydata_to_Cmydata_mut(input: &mut MyData) -> *mut Cmydata {
    let cmydata = Cmydata {
        key: input.key as libc::c_int,
    };
    Box::into_raw(Box::new(cmydata))
}
unsafe fn Cmydata_to_mydata_mut(input: *mut Cmydata) -> &'static mut MyData {
    if input.is_null() {
        panic!("Null pointer passed to Cmydata_to_mydata_mut");
    }
    let cmydata_ref: &Cmydata = &*input;
    let mydata = MyData {
        key: cmydata_ref.key as i32,
    };
    Box::leak(Box::new(mydata))
}
pub fn makedata_idiomatic(key: i32) -> Option<Box<MyData>> {
    let mut boxed_data = Box::new(MyData { key });
    Some(boxed_data)
}
fn makedata(key: libc::c_int) -> *mut Cmydata {
    let idiomatic_key = key as i32;
    let result = makedata_idiomatic(idiomatic_key);
    match result {
        Some(mut idiomatic_data) => {
            let c_struct: *mut Cmydata;
            unsafe {
                c_struct = mydata_to_Cmydata_mut(&mut *idiomatic_data);
            }
            c_struct
        }
        None => std::ptr::null_mut(),
    }
}

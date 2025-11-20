#[derive(Copy, Clone, Debug)]
pub struct MyData {
    pub key: i32,
}
pub fn makedata(key: i32) -> Option<Box<MyData>> {
    let boxed_data = Box::new(MyData { key });
    Some(boxed_data)
}
pub fn compare_func(d1: &MyData, d2: &MyData) -> i32 {
    let key1 = d1.key;
    let key2 = d2.key;
    if key1 == key2 {
        0
    } else if key1 > key2 {
        1
    } else {
        -1
    }
}
pub fn destroy_func(data: Option<Box<MyData>>) {
    if data.is_some() {
    } else {
        panic!("Received a null pointer.");
    }
}
pub fn print_func(d: &MyData) {
    println!("{}", d.key);
}
pub fn print_char_func(data: &MyData) {
    println!("{}", data.key & 127);
}

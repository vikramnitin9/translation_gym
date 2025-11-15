pub fn makedata(key: i32) -> Option<Box<MyData>> {
    // Try to create a new Box on the heap for MyData
    let mut boxed_data = Box::new(MyData { key });
    // Return Some(boxed_data) since Box will automatically manage memory
    Some(boxed_data)
}

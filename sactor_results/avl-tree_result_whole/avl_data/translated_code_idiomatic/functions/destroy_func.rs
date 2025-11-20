pub fn destroy_func(data: Option<Box<MyData>>) {
    if let Some(_) = data {
        // Box will automatically deallocate the memory when it goes out of scope
    } else {
        panic!("Received a null pointer.");
    }
}

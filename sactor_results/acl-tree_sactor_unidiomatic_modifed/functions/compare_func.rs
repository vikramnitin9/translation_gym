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

pub fn print_char_func(data: &MyData) {
    // Directly access the `key` field using safe Rust
    println!("{}", data.key & 127);
}

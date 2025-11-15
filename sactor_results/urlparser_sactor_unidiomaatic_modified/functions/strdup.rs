pub fn strdup(input: &str) -> String {
    // The `to_string` method on a `&str` creates a new `String`
    // that owns its data. This mimics the behavior of `strdup` where
    // it returns a newly allocated copy of the string.
    input.to_string()
}

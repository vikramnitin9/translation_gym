pub fn unhex(c: char) -> i32 {
    fn to_int(c: char, offset: char) -> i32 {
        (c as i32) - (offset as i32)
    }

    match c {
        '0'..='9' => to_int(c, '0'),
        'A'..='F' => to_int(c, 'A') + 10,
        'a'..='f' => to_int(c, 'a') + 10,
        _ => -1,
    }
}

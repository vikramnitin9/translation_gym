#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    clippy::all
)]

pub mod enums {
    include!("../translated_code_unidiomatic/enums/Category.rs");
}
pub use enums::*;

pub mod structs {
    include!("../translated_code_unidiomatic/structs/url_data.rs");
    include!("../translated_code_unidiomatic/structs/url_key_value.rs");
}
pub use structs::*;

pub mod global_vars {
    include!("../translated_code_unidiomatic/global_vars/URL_SCHEMES.rs");
    include!("../translated_code_unidiomatic/global_vars/char_cat.rs");
}
pub use global_vars::{CHAR_CAT, URL_SCHEMES};

extern "C" {
    static mut stderr: *mut libc::FILE;
}

mod unhex_rs {
    use super::*;
    include!("../translated_code_unidiomatic/functions/unhex.rs");
}
pub use unhex_rs::*;

mod decode_percent_rs {
    use super::*;
    include!("../translated_code_unidiomatic/functions/decode_percent.rs");
}
pub use decode_percent_rs::*;

mod scan_decimal_number_rs {
    use super::*;
    include!("../translated_code_unidiomatic/functions/scan_decimal_number.rs");
}
pub use scan_decimal_number_rs::*;

mod scan_part_rs {
    use super::*;
    pub use super::CHAR_CAT;
    include!("../translated_code_unidiomatic/functions/scan_part.rs");
}
pub use scan_part_rs::*;

mod strdup_rs {
    use super::*;
    include!("../translated_code_unidiomatic/functions/strdup.rs");
}
pub use strdup_rs::*;

mod url_print_member_rs {
    use super::*;
    include!("../translated_code_unidiomatic/functions/url_print_member.rs");
}
pub use url_print_member_rs::*;

mod url_data_inspect_rs {
    use super::*;
    include!("../translated_code_unidiomatic/functions/url_data_inspect.rs");
}
pub use url_data_inspect_rs::*;

mod parse_query_string_rs {
    use super::*;
    use super::stderr;
    include!("../translated_code_unidiomatic/functions/parse_query_string.rs");
}
pub use parse_query_string_rs::*;

mod url_free_rs {
    use super::*;
    include!("../translated_code_unidiomatic/functions/url_free.rs");
}
pub use url_free_rs::*;

mod url_get_query_value_rs {
    use super::*;
    include!("../translated_code_unidiomatic/functions/url_get_query_value.rs");
}
pub use url_get_query_value_rs::*;

mod url_is_protocol_rs {
    use super::*;
    pub use super::URL_SCHEMES;
    include!("../translated_code_unidiomatic/functions/url_is_protocol.rs");
}
pub use url_is_protocol_rs::*;

mod url_get_scheme_rs {
    use super::*;
    include!("../translated_code_unidiomatic/functions/url_get_scheme.rs");
}
pub use url_get_scheme_rs::*;

mod url_get_protocol_rs {
    use super::*;
    include!("../translated_code_unidiomatic/functions/url_get_protocol.rs");
}
pub use url_get_protocol_rs::*;

mod url_is_ssh_rs {
    use super::*;
    include!("../translated_code_unidiomatic/functions/url_is_ssh.rs");
}
pub use url_is_ssh_rs::*;

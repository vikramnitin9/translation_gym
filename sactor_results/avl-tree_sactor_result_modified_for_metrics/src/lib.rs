#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    clippy::all
)]

pub mod avl_bf_enums {
    include!("../avl_bf/translated_code_unidiomatic/enums/avltraversal.rs");
}
pub use avl_bf_enums::*;

pub mod avl_bf_structs {
    include!("../avl_bf/translated_code_unidiomatic/structs/avlnode.rs");
    include!("../avl_bf/translated_code_unidiomatic/structs/avltree.rs");
}
pub use avl_bf_structs::*;

pub mod avl_data_structs {
    include!("../avl_data/translated_code_unidiomatic/structs/mydata.rs");
}
pub use avl_data_structs::*;

macro_rules! include_fn {
    ($mod_name:ident, $path:literal) => {
        mod $mod_name {
            #[allow(unused_imports)]
            use super::*;
            include!($path);
        }
        pub use $mod_name::*;
    };
}

// avl_bf functions
include_fn!(avl_apply_rs, "../avl_bf/translated_code_unidiomatic/functions/avl_apply.rs");
include_fn!(
    avl_check_height_rs,
    "../avl_bf/translated_code_unidiomatic/functions/avl_check_height.rs"
);
include_fn!(
    avl_check_order_rs,
    "../avl_bf/translated_code_unidiomatic/functions/avl_check_order.rs"
);
include_fn!(avl_create_rs, "../avl_bf/translated_code_unidiomatic/functions/avl_create.rs");
include_fn!(avl_delete_rs, "../avl_bf/translated_code_unidiomatic/functions/avl_delete.rs");
include_fn!(avl_destroy_rs, "../avl_bf/translated_code_unidiomatic/functions/avl_destroy.rs");
include_fn!(avl_find_rs, "../avl_bf/translated_code_unidiomatic/functions/avl_find.rs");
include_fn!(avl_insert_rs, "../avl_bf/translated_code_unidiomatic/functions/avl_insert.rs");
include_fn!(avl_print_rs, "../avl_bf/translated_code_unidiomatic/functions/avl_print.rs");
include_fn!(
    avl_successor_rs,
    "../avl_bf/translated_code_unidiomatic/functions/avl_successor.rs"
);
include_fn!(check_height_rs, "../avl_bf/translated_code_unidiomatic/functions/check_height.rs");
include_fn!(check_order_rs, "../avl_bf/translated_code_unidiomatic/functions/check_order.rs");
include_fn!(destroy_rs, "../avl_bf/translated_code_unidiomatic/functions/destroy.rs");
include_fn!(
    fix_delete_leftimbalance_rs,
    "../avl_bf/translated_code_unidiomatic/functions/fix_delete_leftimbalance.rs"
);
include_fn!(
    fix_delete_rightimbalance_rs,
    "../avl_bf/translated_code_unidiomatic/functions/fix_delete_rightimbalance.rs"
);
include_fn!(
    fix_insert_leftimbalance_rs,
    "../avl_bf/translated_code_unidiomatic/functions/fix_insert_leftimbalance.rs"
);
include_fn!(
    fix_insert_rightimbalance_rs,
    "../avl_bf/translated_code_unidiomatic/functions/fix_insert_rightimbalance.rs"
);
include_fn!(print_rs, "../avl_bf/translated_code_unidiomatic/functions/print.rs");
include_fn!(rotate_left_rs, "../avl_bf/translated_code_unidiomatic/functions/rotate_left.rs");
include_fn!(rotate_right_rs, "../avl_bf/translated_code_unidiomatic/functions/rotate_right.rs");

// avl_data functions
include_fn!(
    compare_func_rs,
    "../avl_data/translated_code_unidiomatic/functions/compare_func.rs"
);
include_fn!(
    destroy_func_rs,
    "../avl_data/translated_code_unidiomatic/functions/destroy_func.rs"
);
include_fn!(
    makedata_rs,
    "../avl_data/translated_code_unidiomatic/functions/makedata.rs"
);
include_fn!(
    print_char_func_rs,
    "../avl_data/translated_code_unidiomatic/functions/print_char_func.rs"
);
include_fn!(
    print_func_rs,
    "../avl_data/translated_code_unidiomatic/functions/print_func.rs"
);

#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn rand() -> i32;
}

pub fn add_internal(left: i32, right: i32) -> i32 {
    left + right
}

#[unsafe(no_mangle)]
pub extern "C" fn add(left: i32, right: i32) -> i32 {
    add_internal(left, right)
}

#[unsafe(no_mangle)]
pub extern "C" fn add_e(value: i32) -> i32 {
    unsafe { add_internal(value, rand()) }
}

#[unsafe(export_name = "my-add")]
pub extern "C" fn my_add(left: i32, right: i32) -> i32 {
    add_internal(left, right)
}

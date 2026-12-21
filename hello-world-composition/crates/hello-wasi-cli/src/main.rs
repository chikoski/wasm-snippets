wit_bindgen::generate!({
    path: "wit",
    world: "default",
    generate_all,
});

use example::name::name_provider::name;

fn main() {
    let n = name();
    println!("Hello, {}!", n);
}

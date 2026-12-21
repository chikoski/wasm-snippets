wit_bindgen::generate!({
    path: "wit",
    world: "default",
});

use exports::example::name::name_provider::Guest;

struct Component;

impl Guest for Component {
    fn name() -> String {
        "Wasm".to_string()
    }
}

export!(Component);

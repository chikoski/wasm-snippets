wit_bindgen::generate!({
    world: "service",
    generate_all,
});

use exports::example::greeter::greeter::Guest;

struct Component;

impl Guest for Component {
    fn greet(name: String) -> String {
        format!("Hello, {name}!")
    }
}

export!(Component);

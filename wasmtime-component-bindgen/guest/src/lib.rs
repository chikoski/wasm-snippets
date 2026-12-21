wit_bindgen::generate!({
    path: "../wit",
    world: "guest",
});

use exports::example::grep::filter::{Guest, Line, LineList};

struct Component;

impl Guest for Component {
    fn apply(lines: LineList) -> Option<LineList> {
        let matched: Vec<Line> = lines
            .into_iter()
            .filter(|line| line.content.contains("wasm"))
            .collect();

        if matched.is_empty() {
            None
        } else {
            Some(matched)
        }
    }
}

export!(Component);

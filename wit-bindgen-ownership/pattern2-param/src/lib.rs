wit_bindgen::generate!({
    path: "wit",
    world: "pattern-param",
    ownership: Borrowing { duplicate_if_necessary: true },
});

use example::ownership::types::FilterType;

struct Component;

impl Guest for Component {
    fn run(data: Vec<u8>) {
        let line = ScanLine {
            filter_type: FilterType::None,
            data: &data,
        };
        notify(line);
    }
}

export!(Component);

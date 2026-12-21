wit_bindgen::generate!({
    path: "wit",
    world: "pattern-result",
    ownership: Borrowing { duplicate_if_necessary: true },
});

use example::ownership::types::FilterType;

struct Component;

impl Guest for Component {
    fn run(data: Vec<u8>) -> ScanLine {
        let parsed: ScanLine = parse(&data);
        ScanLine {
            filter_type: match parsed.filter_type {
                FilterType::None => FilterType::Sub,
                other => other,
            },
            data: parsed.data,
        }
    }
}

export!(Component);

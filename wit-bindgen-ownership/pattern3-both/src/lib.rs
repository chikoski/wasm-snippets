wit_bindgen::generate!({
    path: "wit",
    world: "pattern-both",
    ownership: Borrowing { duplicate_if_necessary: true },
});

use example::ownership::types::FilterType;

struct Component;

impl Guest for Component {
    fn run(data: Vec<u8>) -> ScanLineResult {
        let input = ScanLineParam {
            filter_type: FilterType::None,
            data: &data,
        };
        modify(input)
    }
}

export!(Component);

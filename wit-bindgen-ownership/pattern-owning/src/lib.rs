wit_bindgen::generate!({
    path: "../pattern3-both/wit",
    world: "pattern-both",
    ownership: Owning,
});

use example::ownership::types::FilterType;

struct Component;

impl Guest for Component {
    fn run(data: Vec<u8>) -> ScanLine {
        let input = ScanLine {
            filter_type: FilterType::None,
            data,
        };
        modify(&input)
    }
}

export!(Component);

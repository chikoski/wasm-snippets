use std::io::BufWriter;

use ferris_says::say;

wit_bindgen::generate!();

use exports::component::hello_world::dimension::{Guest as Dimension, Point};
use exports::component::hello_world::formatter::{FormatError, Guest as Formatter};

struct Component;

impl Dimension for Component {
    fn new_point(x: i32, y: i32) -> Point {
        Point { x, y }
    }
}

impl Formatter for Component {
    fn id(value: String) -> String {
        value
    }

    fn format(value: String) -> Result<String, FormatError> {
        let mut writer = BufWriter::new(Vec::new());
        if say(&value, 70, &mut writer).is_err() {
            return Err(FormatError::Unknown);
        }
        String::from_utf8(writer.buffer().to_vec()).map_err(|_| FormatError::Utf8)
    }

    fn format_point(p: Point) -> Result<String, FormatError> {
        Self::format(format!("({}, {})", p.x, p.y))
    }
}

export!(Component);

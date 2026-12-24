//! The mockup's line icons.

use gpui_kit::component::Icon;
use gpui_kit::*;

pub const GRID: &str = "M3 3h5v5H3zM10 3h5v5h-5zM3 10h5v5H3zM10 10h5v5h-5z";
pub const PLUS: &str = "M9 3.5v11M3.5 9h11";
pub const BACK: &str = "M11 3.5L5.5 9l5.5 5.5";
pub const CHECK: &str = "M4 9.4l3.4 3.4L14 5.6";
pub const CROSS: &str = "M5 5l8 8M13 5l-8 8";
pub const STOP: &str = "M5 5h8v8H5z";
pub const UP: &str = "M9 14.5v-11M4.5 8L9 3.5 13.5 8";
pub const EYE: &str = "M1.8 9S4.5 4.3 9 4.3 16.2 9 16.2 9 13.5 13.7 9 13.7 1.8 9 1.8 9zM9 7a2 2 0 1 0 0 4 2 2 0 0 0 0-4z";
pub const RIGHT: &str = "M7 4.5l4.5 4.5L7 13.5";
pub const DOWN: &str = "M4.5 7l4.5 4.5L13.5 7";
pub const WARN: &str = "M9 3l6.5 11.500h-13zM9 7.500v3M9 12.600v.1";

pub fn icon(path: &'static str, size: f32) -> Icon {
    weighted(path, size, 1.6)
}

pub fn weighted(path: &'static str, size: f32, stroke: f32) -> Icon {
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18" fill="none" stroke="#000" stroke-width="{stroke}" stroke-linecap="round" stroke-linejoin="round"><path d="{path}"/></svg>"##
    );
    Icon::empty()
        .data(svg.as_bytes())
        .size(px(size))
        .flex_none()
}

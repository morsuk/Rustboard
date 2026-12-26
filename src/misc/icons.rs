//! Icons. Each one is a real SVG file in `assets/icons/` that is embedded at build time.
//! They are drawn with `currentColor`, so they follow the theme. To change an icon, edit its file
//! (24x24 viewBox, stroke based); to add one, drop a file there and add a line below.

pub const POINTER: &str = include_str!("../../assets/icons/pointer.svg");
pub const HAND: &str = include_str!("../../assets/icons/hand.svg");
pub const PEN: &str = include_str!("../../assets/icons/pen.svg");
pub const ERASER: &str = include_str!("../../assets/icons/eraser.svg");
pub const LINE: &str = include_str!("../../assets/icons/line.svg");
pub const RECT: &str = include_str!("../../assets/icons/rect.svg");
pub const ELLIPSE: &str = include_str!("../../assets/icons/ellipse.svg");
pub const TEXT: &str = include_str!("../../assets/icons/text.svg");
pub const UNDO: &str = include_str!("../../assets/icons/undo.svg");
pub const REDO: &str = include_str!("../../assets/icons/redo.svg");
pub const SUN: &str = include_str!("../../assets/icons/sun.svg");
pub const MOON: &str = include_str!("../../assets/icons/moon.svg");
pub const PANEL_RIGHT: &str = include_str!("../../assets/icons/panel-right.svg");
pub const CHEVRON: &str = include_str!("../../assets/icons/chevron.svg");
pub const ARROW: &str = include_str!("../../assets/icons/arrow.svg");
pub const DIAMOND: &str = include_str!("../../assets/icons/diamond.svg");
pub const ZOOM_IN: &str = include_str!("../../assets/icons/zoom-in.svg");
pub const ZOOM_OUT: &str = include_str!("../../assets/icons/zoom-out.svg");
pub const FIT: &str = include_str!("../../assets/icons/fit.svg");
pub const POLYGON: &str = include_str!("../../assets/icons/polygon.svg");
pub const CUBE: &str = include_str!("../../assets/icons/cube.svg");
pub const GRAPH: &str = include_str!("../../assets/icons/graph.svg");
pub const ROTATE: &str = include_str!("../../assets/icons/rotate.svg");
pub const USERS: &str = include_str!("../../assets/icons/users.svg");
pub const GLOBE: &str = include_str!("../../assets/icons/globe.svg");
pub const LASSO: &str = include_str!("../../assets/icons/lasso.svg");
pub const HIGHLIGHTER: &str = include_str!("../../assets/icons/highlighter.svg");
pub const PICKER: &str = include_str!("../../assets/icons/picker.svg");
pub const BUCKET: &str = include_str!("../../assets/icons/bucket.svg");
pub const STICKY: &str = include_str!("../../assets/icons/sticky.svg");
pub const MEASURE: &str = include_str!("../../assets/icons/measure.svg");

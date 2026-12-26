pub mod editable;
pub mod expr;
pub mod fill;
pub mod frame;
pub mod graph;
pub mod image;
pub mod polygon;
pub mod shape;
pub mod solid;
pub mod stroke;
pub mod text;

use crate::core::binary::{Reader, Writer};
use crate::core::workspace::ObjectRef;

pub use graph::GraphObject;
pub use image::ImageObject;
pub use polygon::{CircleMode, EdgeStyle, PolygonObject, PolygonSpec};
pub use shape::{ShapeKind, ShapeObject};
pub use solid::SolidObject;
pub use stroke::Stroke;
pub use text::TextObject;

/// One object as a self-contained record: `tag (u8)`, `length (u32)`, `data`.
/// Unknown tags can be skipped thanks to the length, so newer files stay readable.
pub fn encode(object: &ObjectRef) -> Vec<u8> {
    let mut body = Writer::new();
    object.write_binary(&mut body);
    let mut record = Writer::new();
    record.u8(object.tag());
    record.u32(body.buf.len() as u32);
    record.raw(&body.buf);
    record.buf
}

fn decode_body(tag: u8, payload: &[u8]) -> Option<ObjectRef> {
    let mut r = Reader::new(payload);
    match tag {
        1 => Stroke::read_binary(&mut r),
        2 => ShapeObject::read_binary(&mut r),
        3 => PolygonObject::read_binary(&mut r),
        4 => SolidObject::read_binary(&mut r),
        5 => GraphObject::read_binary(&mut r),
        6 => TextObject::read_binary(&mut r),
        7 => ImageObject::read_binary(&mut r),
        _ => None,
    }
}

/// Reads the next record. Outer `None` = the data is damaged (stop);
/// inner `None` = an object we do not understand (skip it).
pub fn read_record(r: &mut Reader) -> Option<Option<ObjectRef>> {
    let tag = r.u8()?;
    let len = r.u32()? as usize;
    let payload = r.take(len)?;
    Some(decode_body(tag, payload))
}

/// Decodes a single record produced by [`encode`].
pub fn decode_record(bytes: &[u8]) -> Option<ObjectRef> {
    read_record(&mut Reader::new(bytes))?
}

/// Reads one line of the old text save format (`whiteboard-v1` files).
pub fn deserialize_legacy(line: &str) -> Option<ObjectRef> {
    let parts: Vec<&str> = line.trim().split('|').collect();
    match *parts.first()? {
        "stroke" => Stroke::from_parts(&parts),
        "shape" => ShapeObject::from_parts(&parts),
        "polygon" => PolygonObject::from_parts(&parts),
        "solid" => SolidObject::from_parts(&parts),
        "graph" => GraphObject::from_parts(&parts),
        "text" => TextObject::from_parts(&parts),
        _ => None,
    }
}

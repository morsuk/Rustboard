use crate::core::color::Color;
use crate::core::style::{DashStyle, FillPattern, ObjectStyle};
use crate::math::bounding_box::BoundingBox;
use crate::math::vector2::Vector2;
use crate::whiteboard::objects::frame::Frame;

pub struct Writer {
    pub buf: Vec<u8>,
}

impl Writer {
    pub fn new() -> Writer {
        Writer { buf: Vec::new() }
    }

    pub fn u8(&mut self, v: u8) {
        self.buf.push(v);
    }

    pub fn bool(&mut self, v: bool) {
        self.buf.push(v as u8);
    }

    pub fn u16(&mut self, v: u16) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    pub fn u32(&mut self, v: u32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    pub fn u64(&mut self, v: u64) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    pub fn f32(&mut self, v: f32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    pub fn str(&mut self, v: &str) {
        self.bytes(v.as_bytes());
    }

    pub fn bytes(&mut self, v: &[u8]) {
        self.u32(v.len() as u32);
        self.buf.extend_from_slice(v);
    }

    pub fn raw(&mut self, v: &[u8]) {
        self.buf.extend_from_slice(v);
    }

    pub fn color(&mut self, c: Color) {
        self.buf.extend_from_slice(&[c.r, c.g, c.b, c.a]);
    }

    pub fn vec2(&mut self, v: Vector2) {
        self.f32(v.x);
        self.f32(v.y);
    }

    pub fn bbox(&mut self, b: BoundingBox) {
        self.f32(b.x0);
        self.f32(b.y0);
        self.f32(b.x1);
        self.f32(b.y1);
    }

    pub fn style(&mut self, s: &ObjectStyle) {
        self.color(s.color);
        self.f32(s.width);
        self.f32(s.opacity);
        match s.fill {
            Some(c) => {
                self.u8(1);
                self.color(c);
            }
            None => self.u8(0),
        }
        self.u8(s.dash.byte());
        self.f32(s.corner_radius);
        self.u8(s.fill_pattern.byte());
        self.f32(s.hatch_gap);
    }

    pub fn frame(&mut self, f: &Frame) {
        self.bbox(f.bbox);
        self.f32(f.rotation);
    }
}

pub struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Reader<'a> {
        Reader { data, pos: 0 }
    }

    pub fn remaining(&self) -> usize {
        self.data.len() - self.pos
    }

    pub fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        if n > self.remaining() {
            return None;
        }
        let slice = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Some(slice)
    }

    pub fn u8(&mut self) -> Option<u8> {
        self.take(1).map(|b| b[0])
    }

    pub fn bool(&mut self) -> Option<bool> {
        self.u8().map(|b| b != 0)
    }

    pub fn u16(&mut self) -> Option<u16> {
        self.take(2).map(|b| u16::from_le_bytes([b[0], b[1]]))
    }

    pub fn u32(&mut self) -> Option<u32> {
        self.take(4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub fn u64(&mut self) -> Option<u64> {
        self.take(8).map(|b| u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]))
    }

    pub fn f32(&mut self) -> Option<f32> {
        self.take(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub fn bytes(&mut self) -> Option<&'a [u8]> {
        let len = self.u32()? as usize;
        self.take(len)
    }

    pub fn str(&mut self) -> Option<String> {
        String::from_utf8(self.bytes()?.to_vec()).ok()
    }

    pub fn color(&mut self) -> Option<Color> {
        let b = self.take(4)?;
        Some(Color::rgba(b[0], b[1], b[2], b[3]))
    }

    pub fn vec2(&mut self) -> Option<Vector2> {
        Some(Vector2::new(self.f32()?, self.f32()?))
    }

    pub fn bbox(&mut self) -> Option<BoundingBox> {
        Some(BoundingBox { x0: self.f32()?, y0: self.f32()?, x1: self.f32()?, y1: self.f32()? })
    }

    pub fn style(&mut self) -> Option<ObjectStyle> {
        let color = self.color()?;
        let width = self.f32()?;
        let opacity = self.f32()?;
        let fill = if self.bool()? { Some(self.color()?) } else { None };
        Some(ObjectStyle {
            color,
            width,
            opacity,
            fill,
            dash: DashStyle::from_byte(self.u8()?),
            corner_radius: self.f32()?,
            fill_pattern: FillPattern::from_byte(self.u8()?),
            hatch_gap: self.f32()?,
        })
    }

    pub fn frame(&mut self) -> Option<Frame> {
        let bbox = self.bbox()?;
        Some(Frame::new(bbox).with_rotation(self.f32()?))
    }
}

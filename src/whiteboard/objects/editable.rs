use crate::whiteboard::objects::frame::Frame;
use crate::whiteboard::objects::graph::GraphSpec;
use crate::whiteboard::objects::polygon::PolygonSpec;
use crate::whiteboard::objects::solid::SolidSpec;
use crate::whiteboard::objects::text::TextSpec;

/// The recipe of a generated object, so its generator can be re-opened.
#[derive(Clone, Debug, PartialEq)]
pub enum EditableSpec {
    Polygon(PolygonSpec),
    Solid(SolidSpec),
    Graph(GraphSpec),
    Text(TextSpec),
}

pub struct Editable {
    pub spec: EditableSpec,
    pub frame: Frame,
    /// How much larger than its natural size the object is drawn (text only; 1.0 otherwise).
    pub scale: f32,
}

use crate::core::color::Color;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DashStyle {
    Solid,
    Dashed,
    Dotted,
}

impl DashStyle {
    pub const ALL: [DashStyle; 3] = [DashStyle::Solid, DashStyle::Dashed, DashStyle::Dotted];

    pub fn label(self) -> &'static str {
        match self {
            DashStyle::Solid => "Solid",
            DashStyle::Dashed => "Dashed",
            DashStyle::Dotted => "Dotted",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            DashStyle::Solid => "solid",
            DashStyle::Dashed => "dashed",
            DashStyle::Dotted => "dotted",
        }
    }

    pub fn byte(self) -> u8 {
        match self {
            DashStyle::Solid => 0,
            DashStyle::Dashed => 1,
            DashStyle::Dotted => 2,
        }
    }

    pub fn from_byte(byte: u8) -> DashStyle {
        match byte {
            1 => DashStyle::Dashed,
            2 => DashStyle::Dotted,
            _ => DashStyle::Solid,
        }
    }

    pub fn from_id(id: &str) -> DashStyle {
        match id {
            "dashed" => DashStyle::Dashed,
            "dotted" => DashStyle::Dotted,
            _ => DashStyle::Solid,
        }
    }

    pub fn pattern(self, width: f32) -> Vec<f64> {
        let w = width.max(1.0) as f64;
        match self {
            DashStyle::Solid => Vec::new(),
            DashStyle::Dashed => vec![w * 4.0, w * 3.0],
            DashStyle::Dotted => vec![0.01, w * 2.2],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FillPattern {
    Solid,
    Hatch,
    Cross,
}

impl FillPattern {
    pub const ALL: [FillPattern; 3] = [FillPattern::Solid, FillPattern::Hatch, FillPattern::Cross];

    pub fn label(self) -> &'static str {
        match self {
            FillPattern::Solid => "Solid",
            FillPattern::Hatch => "Hatch",
            FillPattern::Cross => "Cross",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            FillPattern::Solid => "solid",
            FillPattern::Hatch => "hatch",
            FillPattern::Cross => "cross",
        }
    }

    pub fn byte(self) -> u8 {
        match self {
            FillPattern::Solid => 0,
            FillPattern::Hatch => 1,
            FillPattern::Cross => 2,
        }
    }

    pub fn from_byte(byte: u8) -> FillPattern {
        match byte {
            1 => FillPattern::Hatch,
            2 => FillPattern::Cross,
            _ => FillPattern::Solid,
        }
    }

    pub fn from_id(id: &str) -> FillPattern {
        match id {
            "hatch" => FillPattern::Hatch,
            "cross" => FillPattern::Cross,
            _ => FillPattern::Solid,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObjectStyle {
    pub color: Color,
    pub width: f32,
    pub opacity: f32,
    pub fill: Option<Color>,
    pub dash: DashStyle,
    pub corner_radius: f32,
    pub fill_pattern: FillPattern,
    pub hatch_gap: f32,
}

impl Default for ObjectStyle {
    fn default() -> Self {
        ObjectStyle {
            color: Color::BLACK,
            width: 3.0,
            opacity: 1.0,
            fill: None,
            dash: DashStyle::Solid,
            corner_radius: 0.0,
            fill_pattern: FillPattern::Solid,
            hatch_gap: 8.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EditKind {
    #[default]
    None,
    Polygon,
    Solid,
    Graph,
    Text,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Capabilities {
    pub fill: bool,
    pub dash: bool,
    pub corners: bool,
    pub edit: EditKind,
}

impl Capabilities {
    pub const NONE: Capabilities = Capabilities { fill: false, dash: false, corners: false, edit: EditKind::None };

    pub fn union(self, other: Capabilities) -> Capabilities {
        Capabilities {
            fill: self.fill || other.fill,
            dash: self.dash || other.dash,
            corners: self.corners || other.corners,
            edit: if self.edit == EditKind::None { other.edit } else { self.edit },
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SelectionInfo {
    pub count: usize,
    pub style: ObjectStyle,
    pub caps: Capabilities,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StyleProp {
    Color,
    Fill,
    Width,
    Opacity,
    Corner,
    HatchGap,
}

impl StyleProp {
    pub fn read_number(self, style: &ObjectStyle) -> f64 {
        match self {
            StyleProp::Width => style.width as f64,
            StyleProp::Opacity => (style.opacity * 100.0) as f64,
            StyleProp::Corner => style.corner_radius as f64,
            StyleProp::HatchGap => style.hatch_gap as f64,
            _ => 0.0,
        }
    }

    pub fn write_number(self, style: &mut ObjectStyle, value: f64) {
        match self {
            StyleProp::Width => style.width = value as f32,
            StyleProp::Opacity => style.opacity = (value / 100.0) as f32,
            StyleProp::Corner => style.corner_radius = value as f32,
            StyleProp::HatchGap => style.hatch_gap = value as f32,
            _ => {}
        }
    }

    pub fn read_color(self, style: &ObjectStyle) -> Color {
        match self {
            StyleProp::Fill => style.fill.unwrap_or(DEFAULT_FILL),
            _ => style.color,
        }
    }

    pub fn write_color(self, style: &mut ObjectStyle, value: Color) {
        match self {
            StyleProp::Fill => style.fill = Some(value),
            _ => style.color = value,
        }
    }
}

pub const DEFAULT_FILL: Color = Color { r: 0x4f, g: 0x8c, b: 0xff, a: 255 };

pub const PALETTE: [&str; 8] = [
    "#000000", "#e03131", "#f08c00", "#2f9e44", "#1971c2", "#9c36b5", "#868e96", "#ffffff",
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HistoryInfo {
    pub revision: u64,
    pub undo_total: usize,
    pub undo: Vec<String>,
    pub redo: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MacroInfo {
    pub name: String,
    pub count: usize,
}

pub const MACRO_SLOTS: usize = 10;

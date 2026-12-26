use std::fmt;

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Default for Color {
    fn default() -> Self {
        Color::BLACK
    }
}

impl Color {
    pub const WHITE: Color = Color { r: 255, g: 255, b: 255, a: 255 };
    pub const BLACK: Color = Color { r: 0, g: 0, b: 0, a: 255 };
    pub const RED: Color = Color { r: 255, g: 0, b: 0, a: 255 };
    pub const GREEN: Color = Color { r: 0, g: 255, b: 0, a: 255 };
    pub const BLUE: Color = Color { r: 0, g: 0, b: 255, a: 255 };
    pub const MAGENTA: Color = Color { r: 255, g: 0, b: 255, a: 255 };
    pub const YELLOW: Color = Color { r: 255, g: 255, b: 0, a: 255 };
    pub const CYAN: Color = Color { r: 0, g: 255, b: 255, a: 255 };
    pub const TRANSPARENT: Color = Color { r: 0, g: 0, b: 0, a: 0 };

    pub fn rgb(r: u8, g: u8, b: u8) -> Color {
        Color { r, g, b, a: 255 }
    }

    pub fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
        Color { r, g, b, a }
    }

    pub fn rgba_f32(r: f32, g: f32, b: f32, a: f32) -> Color {
        let to_byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        Color { r: to_byte(r), g: to_byte(g), b: to_byte(b), a: to_byte(a) }
    }

    pub fn hsl(h: f32, s: f32, l: f32) -> Color {
        let h_deg = h.rem_euclid(360.0);

        let saturation = s.clamp(0.0, 1.0);
        let lightness = l.clamp(0.0, 1.0);

        let chroma = (1.0 - (2.0 * lightness - 1.0).abs()) * saturation;
        let intermediate = chroma * (1.0 - (((h_deg / 60.0).rem_euclid(2.0) - 1.0).abs()));

        let (r1, g1, b1) = match h_deg {
            h if h < 60.0 => (chroma, intermediate, 0.0),
            h if h < 120.0 => (intermediate, chroma, 0.0),
            h if h < 180.0 => (0.0, chroma, intermediate),
            h if h < 240.0 => (0.0, intermediate, chroma),
            h if h < 300.0 => (intermediate, 0.0, chroma),
            _ => (chroma, 0.0, intermediate),
        };

        let m = lightness - (chroma / 2.0);
        Color::rgba_f32(r1 + m, g1 + m, b1 + m, 1.0)
    }

    pub fn hex(string: &str) -> Result<Color, HexParseError> {
        if !string.starts_with('#') || !string.is_ascii() {
            return Err(HexParseError::InvalidLength);
        }
        let channel = |range: std::ops::Range<usize>| {
            u8::from_str_radix(&string[range], 16).map_err(HexParseError::InvalidHexCharacter)
        };
        match string.len() {
            7 => Ok(Color::rgb(channel(1..3)?, channel(3..5)?, channel(5..7)?)),
            9 => Ok(Color::rgba(channel(1..3)?, channel(3..5)?, channel(5..7)?, channel(7..9)?)),
            _ => Err(HexParseError::InvalidLength),
        }
    }

    pub fn with_alpha(self, a: u8) -> Color {
        Color { a, ..self }
    }

    pub fn to_hex_string(&self) -> String {
        format!("#{:02x}{:02x}{:02x}{:02x}", self.r, self.g, self.b, self.a)
    }

    pub fn to_hex_rgb(&self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_hex_string())
    }
}

#[derive(Debug)]
pub enum HexParseError {
    InvalidLength,
    InvalidHexCharacter(std::num::ParseIntError),
}

impl fmt::Display for HexParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HexParseError::InvalidLength => {
                write!(f, "HEX string must be exactly 7 (#RRGGBB) or 9 (#RRGGBBAA) characters long")
            }
            HexParseError::InvalidHexCharacter(_) => write!(f, "HEX string contains invalid hex characters"),
        }
    }
}

impl std::error::Error for HexParseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            HexParseError::InvalidHexCharacter(err) => Some(err),
            _ => None,
        }
    }
}

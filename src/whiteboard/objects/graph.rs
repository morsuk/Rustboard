//! Graph (graphing calculator) object: plots up to four functions y = f(x).

use std::rc::Rc;

use web_sys::CanvasRenderingContext2d;

use crate::core::binary::{Reader, Writer};
use crate::core::color::Color;
use crate::core::style::{Capabilities, EditKind, ObjectStyle};
use crate::core::workspace::{ObjectRef, WorkspaceObject};
use crate::math::bounding_box::BoundingBox;
use crate::math::vector2::Vector2;
use crate::whiteboard::objects::editable::{Editable, EditableSpec};
use crate::whiteboard::objects::expr::{parse, Expr};
use crate::whiteboard::objects::fill::{fill_current_path, set_dash};
use crate::whiteboard::objects::frame::Frame;

pub const MAX_FUNCTIONS: usize = 4;
const SAMPLES: usize = 1000;
const MAX_MARKS: usize = 60;

#[derive(Clone, Debug, PartialEq)]
pub struct GraphFunction {
    pub enabled: bool,
    pub expr: String,
    pub color: Color,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GraphSpec {
    pub functions: Vec<GraphFunction>,
    pub x_min: f32,
    pub x_max: f32,
    pub y_min: f32,
    pub y_max: f32,
    /// Fit the y range to the plotted functions.
    pub auto_y: bool,
    pub show_grid: bool,
    pub show_axes: bool,
    pub show_numbers: bool,
    /// Mark roots and intersections of the functions.
    pub show_points: bool,
}

impl Default for GraphSpec {
    fn default() -> Self {
        let palette = [
            Color::rgb(0x19, 0x71, 0xc2),
            Color::rgb(0xe0, 0x31, 0x31),
            Color::rgb(0x2f, 0x9e, 0x44),
            Color::rgb(0x9c, 0x36, 0xb5),
        ];
        let expressions = ["sin(x)", "x^2/4 - 1", "", ""];
        GraphSpec {
            functions: (0..MAX_FUNCTIONS)
                .map(|i| GraphFunction {
                    enabled: !expressions[i].is_empty(),
                    expr: expressions[i].to_string(),
                    color: palette[i],
                })
                .collect(),
            x_min: -6.0,
            x_max: 6.0,
            y_min: -4.0,
            y_max: 4.0,
            auto_y: false,
            show_grid: true,
            show_axes: true,
            show_numbers: true,
            show_points: false,
        }
    }
}

impl GraphSpec {
    fn normalized(mut self) -> GraphSpec {
        self.functions.truncate(MAX_FUNCTIONS);
        while self.functions.len() < MAX_FUNCTIONS {
            self.functions.push(GraphFunction { enabled: false, expr: String::new(), color: Color::BLACK });
        }
        if !(self.x_max > self.x_min) {
            self.x_max = self.x_min + 1.0;
        }
        if !(self.y_max > self.y_min) {
            self.y_max = self.y_min + 1.0;
        }
        self
    }

    /// Characters that would break the save format are dropped.
    pub fn sanitize_expr(text: &str) -> String {
        text.chars().filter(|c| !matches!(c, '|' | '~' | ';' | '\n' | '\r')).take(80).collect()
    }
}

// ---------------------------------------------------------------- geometry

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TickSide {
    /// Label sits below the point (x axis).
    Below,
    /// Label sits left of the point (y axis).
    Left,
}

/// Everything to draw, in the unit square (y down), independent of the object's size.
#[derive(Clone, Debug, Default)]
pub struct GraphGeometry {
    pub grid: Vec<[Vector2; 2]>,
    pub axes: Vec<[Vector2; 2]>,
    pub ticks: Vec<(Vector2, String, TickSide)>,
    pub curves: Vec<(Color, Vec<Vec<Vector2>>)>,
    pub marks: Vec<Vector2>,
    /// The y range that is actually shown (differs from the spec when `auto_y` is on).
    pub y_range: (f32, f32),
}

fn nice_step(raw: f64) -> f64 {
    let raw = raw.max(1e-9);
    let pow = 10f64.powf(raw.log10().floor());
    let m = raw / pow;
    let nice = if m < 1.5 {
        1.0
    } else if m < 3.5 {
        2.0
    } else if m < 7.5 {
        5.0
    } else {
        10.0
    };
    nice * pow
}

fn format_tick(v: f64, step: f64) -> String {
    if v.abs() < step * 1e-6 {
        return "0".to_string();
    }
    if v.abs() >= 1e6 || v.abs() < 1e-4 {
        return format!("{v:.1e}");
    }
    let decimals = (-step.log10().floor()).max(0.0) as usize;
    format!("{v:.decimals$}")
}

fn bisect(f: &dyn Fn(f64) -> f64, mut a: f64, mut b: f64) -> f64 {
    let fa = f(a);
    for _ in 0..40 {
        let m = (a + b) / 2.0;
        let fm = f(m);
        if (fm < 0.0) == (fa < 0.0) {
            a = m;
        } else {
            b = m;
        }
    }
    (a + b) / 2.0
}

/// Points where `f` changes sign (excluding jumps across poles).
fn zero_crossings(f: &dyn Fn(f64) -> f64, x0: f64, x1: f64, tolerance: f64, out: &mut Vec<(f64, f64)>) {
    let mut previous: Option<(f64, f64)> = None;
    for i in 0..=SAMPLES {
        let x = x0 + (x1 - x0) * i as f64 / SAMPLES as f64;
        let y = f(x);
        if !y.is_finite() {
            previous = None;
            continue;
        }
        if let Some((px, py)) = previous {
            if (py < 0.0) != (y < 0.0) && py != 0.0 {
                let root = bisect(f, px, x);
                let value = f(root);
                if value.is_finite() && value.abs() <= tolerance {
                    out.push((root, value));
                }
            }
        }
        previous = Some((x, y));
    }
}

pub fn generate(spec: &GraphSpec) -> GraphGeometry {
    let (x0, x1) = (spec.x_min as f64, spec.x_max as f64);
    let compiled: Vec<(Color, Expr, bool)> = spec
        .functions
        .iter()
        .filter(|f| f.enabled)
        .filter_map(|f| parse(&f.expr).ok().map(|e| (f.color, e, true)))
        .collect();

    // y range
    let (mut y0, mut y1) = (spec.y_min as f64, spec.y_max as f64);
    if spec.auto_y {
        let mut lo = f64::MAX;
        let mut hi = f64::MIN;
        for (_, expr, _) in &compiled {
            for i in 0..=SAMPLES {
                let y = expr.eval(x0 + (x1 - x0) * i as f64 / SAMPLES as f64);
                if y.is_finite() && y.abs() < 1e4 {
                    lo = lo.min(y);
                    hi = hi.max(y);
                }
            }
        }
        if lo <= hi {
            let pad = ((hi - lo) * 0.1).max(0.5);
            y0 = lo - pad;
            y1 = hi + pad;
        }
    }
    if !(y1 > y0) {
        y1 = y0 + 1.0;
    }

    let to_unit = |x: f64, y: f64| -> Vector2 {
        Vector2::new(((x - x0) / (x1 - x0)) as f32, (1.0 - (y - y0) / (y1 - y0)) as f32)
    };
    let mut g = GraphGeometry { y_range: (y0 as f32, y1 as f32), ..GraphGeometry::default() };

    // Grid + axes + tick labels
    let x_step = nice_step((x1 - x0) / 8.0);
    let y_step = nice_step((y1 - y0) / 6.0);
    let axis_y = if y0 <= 0.0 && y1 >= 0.0 { 0.0 } else { y0 };
    let axis_x = if x0 <= 0.0 && x1 >= 0.0 { 0.0 } else { x0 };

    let mut x = (x0 / x_step).ceil() * x_step;
    while x <= x1 + x_step * 1e-6 {
        if spec.show_grid {
            g.grid.push([to_unit(x, y0), to_unit(x, y1)]);
        }
        if spec.show_numbers && x.abs() > x_step * 1e-6 {
            g.ticks.push((to_unit(x, axis_y), format_tick(x, x_step), TickSide::Below));
        }
        x += x_step;
    }
    let mut y = (y0 / y_step).ceil() * y_step;
    while y <= y1 + y_step * 1e-6 {
        if spec.show_grid {
            g.grid.push([to_unit(x0, y), to_unit(x1, y)]);
        }
        if spec.show_numbers && y.abs() > y_step * 1e-6 {
            g.ticks.push((to_unit(axis_x, y), format_tick(y, y_step), TickSide::Left));
        }
        y += y_step;
    }
    if spec.show_axes {
        g.axes.push([to_unit(x0, axis_y), to_unit(x1, axis_y)]);
        g.axes.push([to_unit(axis_x, y0), to_unit(axis_x, y1)]);
    }

    // Curves, split wherever the function is undefined or jumps (poles, asymptotes).
    let span = y1 - y0;
    for (color, expr, _) in &compiled {
        let mut segments: Vec<Vec<Vector2>> = Vec::new();
        let mut current: Vec<Vector2> = Vec::new();
        let mut last_y: Option<f64> = None;
        for i in 0..=SAMPLES {
            let x = x0 + (x1 - x0) * i as f64 / SAMPLES as f64;
            let y = expr.eval(x);
            let ok = y.is_finite() && y.abs() < span * 1e3 + 1e3;
            let jump = matches!(last_y, Some(prev) if (y - prev).abs() > span * 2.0);
            if !ok || jump {
                if current.len() > 1 {
                    segments.push(std::mem::take(&mut current));
                } else {
                    current.clear();
                }
            }
            if ok {
                current.push(to_unit(x, y));
                last_y = Some(y);
            } else {
                last_y = None;
            }
        }
        if current.len() > 1 {
            segments.push(current);
        }
        g.curves.push((*color, segments));
    }

    // Roots and intersections
    if spec.show_points {
        let mut found: Vec<(f64, f64)> = Vec::new();
        let tolerance = span * 1e-3;
        for (_, expr, _) in &compiled {
            zero_crossings(&|x| expr.eval(x), x0, x1, tolerance, &mut found);
        }
        for i in 0..compiled.len() {
            for j in (i + 1)..compiled.len() {
                let (a, b) = (&compiled[i].1, &compiled[j].1);
                let mut crossings = Vec::new();
                zero_crossings(&|x| a.eval(x) - b.eval(x), x0, x1, tolerance, &mut crossings);
                for (x, _) in crossings {
                    found.push((x, a.eval(x)));
                }
            }
        }
        for (x, y) in found.into_iter().take(MAX_MARKS) {
            if y >= y0 && y <= y1 {
                g.marks.push(to_unit(x, y));
            }
        }
    }
    g
}

// ---------------------------------------------------------------- object

#[derive(Clone)]
pub struct GraphObject {
    id: u64,
    spec: GraphSpec,
    style: ObjectStyle,
    frame: Frame,
    geometry: Rc<GraphGeometry>,
}

impl GraphObject {
    pub fn new(spec: GraphSpec, style: ObjectStyle, frame: Frame) -> Self {
        let spec = spec.normalized();
        let geometry = Rc::new(generate(&spec));
        GraphObject { id: 0, spec, style, frame, geometry }
    }

    /// A graph centred on `center` whose longer side is `max_side`; its aspect follows the ranges.
    pub fn placed(spec: GraphSpec, style: ObjectStyle, center: Vector2, max_side: f32) -> Self {
        let width = max_side;
        let height = max_side * 0.72;
        Self::new(spec, style, Frame::centered(center, Vector2::new(width, height)))
    }

    pub fn with_rotation(mut self, rotation: f32) -> Self {
        self.frame.rotation = rotation;
        self
    }

    fn to_world(&self, unit: Vector2) -> Vector2 {
        let b = self.frame.bbox;
        Vector2::new(b.x0 + unit.x * b.width(), b.y0 + unit.y * b.height())
    }

    pub fn from_parts(parts: &[&str]) -> Option<ObjectRef> {
        // graph|funcs|xmin|xmax|ymin|ymax|auto_y|grid|axes|numbers|points|color|width|opacity|fill|x0|y0|x1|y1|rotation
        if parts.len() < 20 {
            return None;
        }
        let flag = |i: usize| parts[i] == "1";
        let number = |i: usize| parts[i].parse::<f32>().ok();
        let functions: Vec<GraphFunction> = parts[1]
            .split(';')
            .filter_map(|item| {
                let mut fields = item.splitn(3, '~');
                let enabled = fields.next()? == "1";
                let color = Color::hex(fields.next()?).ok()?;
                let expr = fields.next()?.to_string();
                Some(GraphFunction { enabled, expr, color })
            })
            .collect();
        let spec = GraphSpec {
            functions,
            x_min: number(2)?,
            x_max: number(3)?,
            y_min: number(4)?,
            y_max: number(5)?,
            auto_y: flag(6),
            show_grid: flag(7),
            show_axes: flag(8),
            show_numbers: flag(9),
            show_points: flag(10),
        };
        let style = ObjectStyle {
            color: Color::hex(parts[11]).ok()?,
            width: number(12)?,
            opacity: number(13)?,
            fill: if parts[14] == "-" { None } else { Some(Color::hex(parts[14]).ok()?) },
            ..ObjectStyle::default()
        };
        let frame = Frame::new(BoundingBox::from_values(number(15)?, number(16)?, number(17)?, number(18)?))
            .with_rotation(number(19)?);
        Some(Rc::new(GraphObject::new(spec, style, frame)))
    }
}

impl WorkspaceObject for GraphObject {
    fn draw(&self, ctx: &CanvasRenderingContext2d) {
        let b = self.frame.bbox;
        let style = &self.style;
        let g = &self.geometry;

        ctx.save();
        ctx.set_global_alpha(style.opacity as f64);
        self.frame.apply(ctx);

        // Background
        ctx.begin_path();
        ctx.rect(b.x0 as f64, b.y0 as f64, b.width() as f64, b.height() as f64);
        match style.fill {
            Some(fill) => fill_current_path(ctx, fill, style.fill_pattern, style.hatch_gap, b),
            None => {
                ctx.set_fill_style_str("#ffffff");
                ctx.fill();
            }
        }

        // Everything below is clipped to the plot area.
        ctx.save();
        ctx.begin_path();
        ctx.rect(b.x0 as f64, b.y0 as f64, b.width() as f64, b.height() as f64);
        ctx.clip();

        ctx.set_line_cap("butt");
        ctx.set_line_join("round");
        set_dash(ctx, &[]);

        let line = |a: Vector2, c: Vector2| {
            let (a, c) = (self.to_world(a), self.to_world(c));
            ctx.move_to(a.x as f64, a.y as f64);
            ctx.line_to(c.x as f64, c.y as f64);
        };

        if !g.grid.is_empty() {
            ctx.begin_path();
            for [a, c] in &g.grid {
                line(*a, *c);
            }
            ctx.set_stroke_style_str("rgba(0, 0, 0, 0.13)");
            ctx.set_line_width(1.0);
            ctx.stroke();
        }
        if !g.axes.is_empty() {
            ctx.begin_path();
            for [a, c] in &g.axes {
                line(*a, *c);
            }
            ctx.set_stroke_style_str("rgba(0, 0, 0, 0.75)");
            ctx.set_line_width(1.6);
            ctx.stroke();
        }

        ctx.set_line_join("round");
        ctx.set_line_cap("round");
        ctx.set_line_width(2.2);
        for (color, segments) in &g.curves {
            ctx.set_stroke_style_str(&color.to_hex_string());
            ctx.begin_path();
            for segment in segments {
                for (i, p) in segment.iter().enumerate() {
                    let w = self.to_world(*p);
                    if i == 0 {
                        ctx.move_to(w.x as f64, w.y as f64);
                    } else {
                        ctx.line_to(w.x as f64, w.y as f64);
                    }
                }
            }
            ctx.stroke();
        }

        // Roots / intersections
        ctx.set_fill_style_str("#ffffff");
        ctx.set_stroke_style_str("#222222");
        ctx.set_line_width(1.5);
        for mark in &g.marks {
            let w = self.to_world(*mark);
            ctx.begin_path();
            let _ = ctx.arc(w.x as f64, w.y as f64, 3.6, 0.0, std::f64::consts::TAU);
            ctx.fill();
            ctx.stroke();
        }

        // Tick numbers
        if !g.ticks.is_empty() {
            ctx.set_font("11px system-ui, sans-serif");
            ctx.set_fill_style_str("rgba(0, 0, 0, 0.75)");
            for (at, text, side) in &g.ticks {
                let w = self.to_world(*at);
                match side {
                    TickSide::Below => {
                        ctx.set_text_align("center");
                        ctx.set_text_baseline("top");
                        let _ = ctx.fill_text(text, w.x as f64, w.y as f64 + 3.0);
                    }
                    TickSide::Left => {
                        ctx.set_text_align("right");
                        ctx.set_text_baseline("middle");
                        let _ = ctx.fill_text(text, w.x as f64 - 4.0, w.y as f64);
                    }
                }
            }
        }

        // Legend
        ctx.set_font("12px system-ui, sans-serif");
        ctx.set_text_align("left");
        ctx.set_text_baseline("top");
        let mut row = 0.0;
        for f in self.spec.functions.iter().filter(|f| f.enabled && parse(&f.expr).is_ok()) {
            ctx.set_fill_style_str(&f.color.to_hex_string());
            let _ = ctx.fill_text(&format!("y = {}", f.expr.trim().trim_start_matches("y=").trim()), b.x0 as f64 + 8.0, b.y0 as f64 + 6.0 + row);
            row += 16.0;
        }
        ctx.restore();

        // Border
        ctx.set_stroke_style_str(&style.color.to_hex_string());
        ctx.set_line_width(style.width as f64);
        ctx.set_line_join("miter");
        ctx.stroke_rect(b.x0 as f64, b.y0 as f64, b.width() as f64, b.height() as f64);
        ctx.restore();
    }

    fn bounds(&self) -> BoundingBox {
        self.frame.aabb().inflate(Vector2::new(self.style.width, self.style.width))
    }

    fn geometry_bounds(&self) -> BoundingBox {
        self.frame.aabb()
    }

    fn hit_test(&self, point: Vector2, tolerance: f32) -> bool {
        let local = self.frame.to_local(point);
        let grow = Vector2::new(tolerance * 2.0, tolerance * 2.0);
        self.frame.bbox.inflate(grow).point_intersects(local)
    }

    fn translated(&self, delta: Vector2) -> ObjectRef {
        Rc::new(GraphObject { frame: self.frame.translated(delta), ..self.clone() })
    }

    fn rotated(&self, angle: f32, center: Vector2) -> ObjectRef {
        Rc::new(GraphObject { frame: self.frame.rotated(angle, center), ..self.clone() })
    }

    fn resized(&self, from: BoundingBox, to: BoundingBox) -> ObjectRef {
        Rc::new(GraphObject { frame: self.frame.resized(from, to), ..self.clone() })
    }

    fn style(&self) -> ObjectStyle {
        self.style
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities { fill: true, dash: false, corners: false, edit: EditKind::Graph }
    }

    fn with_style(&self, new: ObjectStyle) -> ObjectRef {
        Rc::new(GraphObject {
            style: ObjectStyle {
                width: new.width.max(0.5),
                opacity: new.opacity.clamp(0.0, 1.0),
                ..new
            },
            ..self.clone()
        })
    }

    fn editable(&self) -> Option<Editable> {
        Some(Editable { spec: EditableSpec::Graph(self.spec.clone()), frame: self.frame, scale: 1.0 })
    }

    fn id(&self) -> u64 {
        self.id
    }

    fn with_id(&self, id: u64) -> ObjectRef {
        Rc::new(GraphObject { id, ..self.clone() })
    }

    fn tag(&self) -> u8 {
        5
    }

    fn write_binary(&self, w: &mut Writer) {
        let s = &self.spec;
        w.u8(s.functions.len() as u8);
        for f in &s.functions {
            w.bool(f.enabled);
            w.color(f.color);
            w.str(&f.expr);
        }
        w.f32(s.x_min);
        w.f32(s.x_max);
        w.f32(s.y_min);
        w.f32(s.y_max);
        w.bool(s.auto_y);
        w.bool(s.show_grid);
        w.bool(s.show_axes);
        w.bool(s.show_numbers);
        w.bool(s.show_points);
        w.style(&self.style);
        w.frame(&self.frame);
    }
}


impl GraphObject {
    pub fn read_binary(r: &mut Reader) -> Option<ObjectRef> {
        let count = r.u8()? as usize;
        let mut functions = Vec::new();
        for _ in 0..count {
            functions.push(GraphFunction { enabled: r.bool()?, color: r.color()?, expr: r.str()? });
        }
        let spec = GraphSpec {
            functions,
            x_min: r.f32()?,
            x_max: r.f32()?,
            y_min: r.f32()?,
            y_max: r.f32()?,
            auto_y: r.bool()?,
            show_grid: r.bool()?,
            show_axes: r.bool()?,
            show_numbers: r.bool()?,
            show_points: r.bool()?,
        };
        let style = r.style()?;
        let frame = r.frame()?;
        Some(Rc::new(GraphObject::new(spec, style, frame)))
    }
}

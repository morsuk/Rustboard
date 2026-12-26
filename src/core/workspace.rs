use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use web_sys::CanvasRenderingContext2d;

use crate::core::style::{Capabilities, EditKind, HistoryInfo, MacroInfo, ObjectStyle, SelectionInfo, MACRO_SLOTS};
use crate::core::binary::{Reader, Writer};
use crate::core::quadtree::QuadTree;
use crate::math::bounding_box::BoundingBox;
use crate::math::vector2::Vector2;
use crate::whiteboard::objects::{self, editable::Editable};

pub trait WorkspaceObject {
    fn draw(&self, ctx: &CanvasRenderingContext2d);
    fn bounds(&self) -> BoundingBox;
    fn geometry_bounds(&self) -> BoundingBox {
        self.bounds()
    }
    fn hit_test(&self, point: Vector2, tolerance: f32) -> bool {
        self.bounds()
            .inflate(Vector2::new(tolerance * 2.0, tolerance * 2.0))
            .point_intersects(point)
    }
    fn translated(&self, delta: Vector2) -> ObjectRef;
    fn rotated(&self, angle: f32, center: Vector2) -> ObjectRef;
    fn resized(&self, from: BoundingBox, to: BoundingBox) -> ObjectRef;

    fn style(&self) -> ObjectStyle;
    fn capabilities(&self) -> Capabilities {
        Capabilities::NONE
    }
    fn with_style(&self, style: ObjectStyle) -> ObjectRef;

    fn editable(&self) -> Option<Editable> {
        None
    }

    fn id(&self) -> u64;
    fn with_id(&self, id: u64) -> ObjectRef;
    fn tag(&self) -> u8;
    fn write_binary(&self, w: &mut Writer);
}

pub type ObjectRef = Rc<dyn WorkspaceObject>;

const BOARD_MAGIC: &[u8; 4] = b"WBRD";
const SYNC_MAGIC: &[u8; 4] = b"WBSY";
const MACRO_MAGIC: &[u8; 4] = b"WBMC";
const FORMAT_VERSION: u16 = 2;

pub fn map_axis(v: f32, a0: f32, a1: f32, b0: f32, b1: f32) -> f32 {
    let len = a1 - a0;
    if len.abs() < 1e-4 {
        v - a0 + b0
    } else {
        b0 + (v - a0) / len * (b1 - b0)
    }
}

pub fn map_point(p: Vector2, from: BoundingBox, to: BoundingBox) -> Vector2 {
    Vector2::new(
        map_axis(p.x, from.x0, from.x1, to.x0, to.x1),
        map_axis(p.y, from.y0, from.y1, to.y0, to.y1),
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handle {
    NorthWest,
    North,
    NorthEast,
    East,
    SouthEast,
    South,
    SouthWest,
    West,
}

impl Handle {
    pub const ALL: [Handle; 8] = [
        Handle::NorthWest,
        Handle::North,
        Handle::NorthEast,
        Handle::East,
        Handle::SouthEast,
        Handle::South,
        Handle::SouthWest,
        Handle::West,
    ];

    fn axes(self) -> (i8, i8) {
        match self {
            Handle::NorthWest => (-1, -1),
            Handle::North => (0, -1),
            Handle::NorthEast => (1, -1),
            Handle::East => (1, 0),
            Handle::SouthEast => (1, 1),
            Handle::South => (0, 1),
            Handle::SouthWest => (-1, 1),
            Handle::West => (-1, 0),
        }
    }

    pub fn position(self, b: BoundingBox) -> Vector2 {
        let (ax, ay) = self.axes();
        let x = match ax {
            -1 => b.x0,
            1 => b.x1,
            _ => (b.x0 + b.x1) * 0.5,
        };
        let y = match ay {
            -1 => b.y0,
            1 => b.y1,
            _ => (b.y0 + b.y1) * 0.5,
        };
        Vector2::new(x, y)
    }
}

#[derive(Clone, Copy)]
enum ViewAnim {
    Anchored { anchor_screen: Vector2, anchor_world: Vector2, target_zoom: f32 },
    Goto { target_pan: Vector2, target_zoom: f32 },
}

#[derive(Clone, Copy)]
enum Gesture {
    Idle,
    Panning { anchor_screen: Vector2, anchor_pan: Vector2 },
}

enum Transform {
    Move {
        originals: Vec<(usize, ObjectRef)>,
        origin: Vector2,
    },
    Resize {
        originals: Vec<(usize, ObjectRef)>,
        from: BoundingBox,
        handle: Handle,
        pad: f32,
        grab_offset: Vector2,
    },
    Rotate {
        originals: Vec<(usize, ObjectRef)>,
        center: Vector2,
        start_angle: f32,
    },
}

struct HistoryEntry {
    label: String,
    objects: Vec<ObjectRef>,
}

struct SpatialCache {
    tree: Option<QuadTree>,
    built_len: usize,
    extra: Vec<usize>,
}

#[derive(Clone)]
struct Macro {
    name: String,
    objects: Vec<ObjectRef>,
}

pub struct Workspace {
    macros: Vec<Option<Macro>>,
    spatial: RefCell<SpatialCache>,
    revision: u64,
    pan: Vector2,
    zoom: f32,
    anim: Option<ViewAnim>,
    pub grid_size: f32,
    objects: Vec<ObjectRef>,
    selection: Vec<usize>,
    clipboard: Vec<ObjectRef>,
    paste_count: u32,
    undo_stack: Vec<HistoryEntry>,
    redo_stack: Vec<HistoryEntry>,
    history_revision: u64,
    edit_open: bool,
    gesture: Gesture,
    transform: Option<Transform>,
}

impl Workspace {
    pub const MIN_ZOOM: f32 = 0.05;
    pub const MAX_ZOOM: f32 = 16.0;
    const HISTORY_LIMIT: usize = 500;
    const HISTORY_BUDGET: usize = 1_500_000;
    const ANIM_TAU_MS: f64 = 70.0;
    const MIN_SIZE: f32 = 2.0;
    pub const FRAME_PAD_PX: f32 = 6.0;
    pub const HANDLE_HIT_PX: f32 = 9.0;
    pub const ROTATE_OFFSET_PX: f32 = 26.0;

    pub fn new() -> Self {
        Workspace {
            macros: vec![None; MACRO_SLOTS],
            spatial: RefCell::new(SpatialCache { tree: None, built_len: 0, extra: Vec::new() }),
            revision: 0,
            pan: Vector2::ZERO,
            zoom: 1f32,
            anim: None,
            grid_size: 25f32,
            objects: Vec::new(),
            selection: Vec::new(),
            clipboard: Vec::new(),
            paste_count: 0,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            history_revision: 0,
            edit_open: false,
            gesture: Gesture::Idle,
            transform: None,
        }
    }


    #[inline]
    pub fn pan(&self) -> Vector2 {
        self.pan
    }

    #[inline]
    pub fn zoom(&self) -> f32 {
        self.zoom
    }

    #[inline]
    pub fn screen_to_world(&self, screen_vector: Vector2) -> Vector2 {
        (screen_vector - self.pan) / self.zoom
    }

    #[inline]
    pub fn world_to_screen(&self, world_vector: Vector2) -> Vector2 {
        world_vector * self.zoom + self.pan
    }

    pub fn snap_to_grid(&self, world_vector: Vector2) -> Vector2 {
        Vector2::new(
            (world_vector.x / self.grid_size).round() * self.grid_size,
            (world_vector.y / self.grid_size).round() * self.grid_size,
        )
    }

    fn shift_animation(&mut self, delta: Vector2) {
        match &mut self.anim {
            Some(ViewAnim::Anchored { anchor_screen, .. }) => *anchor_screen += delta,
            Some(ViewAnim::Goto { target_pan, .. }) => *target_pan += delta,
            None => {}
        }
    }

    pub fn pan_by(&mut self, screen_delta: Vector2) {
        self.pan += screen_delta;
        self.shift_animation(screen_delta);
    }

    pub fn zoom_at(&mut self, anchor_screen: Vector2, factor: f32) {
        let current_target = match self.anim {
            Some(ViewAnim::Anchored { target_zoom, .. }) | Some(ViewAnim::Goto { target_zoom, .. }) => target_zoom,
            None => self.zoom,
        };
        let target_zoom = (current_target * factor).clamp(Self::MIN_ZOOM, Self::MAX_ZOOM);
        self.anim = Some(ViewAnim::Anchored {
            anchor_screen,
            anchor_world: self.screen_to_world(anchor_screen),
            target_zoom,
        });
    }

    pub fn animate_to(&mut self, target_pan: Vector2, target_zoom: f32) {
        self.anim = Some(ViewAnim::Goto {
            target_pan,
            target_zoom: target_zoom.clamp(Self::MIN_ZOOM, Self::MAX_ZOOM),
        });
    }

    pub fn reset_view(&mut self) {
        self.animate_to(Vector2::ZERO, 1.0);
    }

    pub fn fit_to_content(&mut self, width: f32, height: f32) {
        let Some(bounds) = self.content_bounds() else {
            self.reset_view();
            return;
        };
        let margin = 48.0;
        let bw = bounds.width().max(1.0) + margin * 2.0;
        let bh = bounds.height().max(1.0) + margin * 2.0;
        let zoom = (width / bw).min(height / bh).clamp(Self::MIN_ZOOM, 4.0);
        let center = bounds.center();
        let pan = Vector2::new(width / 2.0, height / 2.0) - center * zoom;
        self.animate_to(pan, zoom);
    }

    pub fn step_animation(&mut self, dt_ms: f64) -> bool {
        let Some(anim) = self.anim else { return false };
        let k = (1.0 - (-dt_ms / Self::ANIM_TAU_MS).exp()) as f32;
        match anim {
            ViewAnim::Anchored { anchor_screen, anchor_world, target_zoom } => {
                let mut zoom = self.zoom * (target_zoom / self.zoom).powf(k);
                if (zoom / target_zoom - 1.0).abs() < 0.002 {
                    zoom = target_zoom;
                    self.anim = None;
                }
                self.zoom = zoom;
                self.pan = anchor_screen - anchor_world * zoom;
            }
            ViewAnim::Goto { target_pan, target_zoom } => {
                let mut zoom = self.zoom * (target_zoom / self.zoom).powf(k);
                let mut pan = self.pan + (target_pan - self.pan) * k;
                if (zoom / target_zoom - 1.0).abs() < 0.002 && (target_pan - pan).magnitude() < 0.5 {
                    zoom = target_zoom;
                    pan = target_pan;
                    self.anim = None;
                }
                self.zoom = zoom;
                self.pan = pan;
            }
        }
        true
    }

    pub fn begin_pan(&mut self, screen: Vector2) {
        self.gesture = Gesture::Panning { anchor_screen: screen, anchor_pan: self.pan };
    }

    pub fn pan_to(&mut self, screen: Vector2) {
        if let Gesture::Panning { anchor_screen, anchor_pan } = self.gesture {
            let new_pan = anchor_pan + (screen - anchor_screen);
            let delta = new_pan - self.pan;
            self.pan = new_pan;
            self.shift_animation(delta);
        }
    }

    pub fn is_panning(&self) -> bool {
        matches!(self.gesture, Gesture::Panning { .. })
    }

    pub fn end_pan(&mut self) {
        self.gesture = Gesture::Idle;
    }


    fn objects_changed(&mut self) {
        self.revision += 1;
        let cache = self.spatial.get_mut();
        cache.tree = None;
        cache.extra.clear();
    }

    fn object_touched(&mut self, index: usize) {
        self.revision += 1;
        let cache = self.spatial.get_mut();
        if cache.tree.is_some() {
            cache.extra.push(index);
            if cache.extra.len() > 512 {
                cache.tree = None;
                cache.extra.clear();
            }
        }
    }

    pub fn objects_revision(&self) -> u64 {
        self.revision
    }

    pub fn candidates(&self, rect: BoundingBox) -> Vec<usize> {
        let mut cache = self.spatial.borrow_mut();
        if cache.tree.is_none() || cache.built_len != self.objects.len() {
            let entries: Vec<(u32, BoundingBox)> = self
                .objects
                .iter()
                .enumerate()
                .map(|(i, o)| (i as u32, o.bounds()))
                .collect();
            cache.tree = Some(QuadTree::build(entries));
            cache.built_len = self.objects.len();
            cache.extra.clear();
        }
        let mut found = Vec::new();
        if let Some(tree) = &cache.tree {
            tree.query(rect, &mut found);
        }
        for &index in &cache.extra {
            if let Some(object) = self.objects.get(index) {
                if object.bounds().intersects(rect) {
                    found.push(index);
                }
            }
        }
        found.sort_unstable();
        found.dedup();
        found
    }


    pub fn objects(&self) -> &[ObjectRef] {
        &self.objects
    }

    pub fn content_bounds(&self) -> Option<BoundingBox> {
        self.objects.iter().map(|o| o.bounds()).reduce(|a, b| a.union(b))
    }

    pub fn checkpoint(&mut self, label: impl Into<String>) {
        self.undo_stack.push(HistoryEntry { label: label.into(), objects: self.objects.clone() });
        if self.undo_stack.len() > Self::HISTORY_LIMIT {
            self.undo_stack.remove(0);
        }
        let mut cost: usize = self.undo_stack.iter().map(|e| e.objects.len()).sum();
        while cost > Self::HISTORY_BUDGET && self.undo_stack.len() > 1 {
            cost -= self.undo_stack.remove(0).objects.len();
        }
        self.redo_stack.clear();
        self.history_revision += 1;
    }

    pub fn checkpoint_once(&mut self, label: impl Into<String>) {
        if !self.edit_open {
            self.checkpoint(label);
            self.edit_open = true;
        }
    }

    pub fn end_edit(&mut self) {
        self.edit_open = false;
    }

    pub fn fresh_id() -> u64 {
        loop {
            let high = (js_sys::Math::random() * 4294967296.0) as u64;
            let low = (js_sys::Math::random() * 4294967296.0) as u64;
            let id = (high << 32) | low;
            if id != 0 {
                return id;
            }
        }
    }

    pub fn add_object(&mut self, object: ObjectRef, label: impl Into<String>) {
        self.checkpoint(label);
        self.objects.push(object.with_id(Self::fresh_id()));
        self.objects_changed();
    }

    pub fn add_and_select(&mut self, object: ObjectRef, label: impl Into<String>) {
        self.add_object(object, label);
        self.select_only(self.objects.len() - 1);
    }

    pub fn replace_object(&mut self, index: usize, object: ObjectRef, label: impl Into<String>) {
        if index < self.objects.len() {
            self.checkpoint(label);
            let id = self.objects[index].id();
            self.objects[index] = object.with_id(id);
            self.object_touched(index);
        }
    }

    pub fn selected_editable(&self) -> Option<(usize, Editable, ObjectStyle)> {
        if self.selection.len() != 1 {
            return None;
        }
        let index = self.selection[0];
        let object = self.objects.get(index)?;
        Some((index, object.editable()?, object.style()))
    }

    pub fn erase_at(&mut self, world: Vector2, radius: f32) -> bool {
        let area = BoundingBox::from_vectors(world, world).inflate(Vector2::new(radius * 2.0, radius * 2.0));
        let doomed: Vec<usize> = self
            .candidates(area)
            .into_iter()
            .filter(|i| self.objects[*i].hit_test(world, radius))
            .collect();
        if doomed.is_empty() {
            return false;
        }
        self.checkpoint_once("Erase");
        let mut index = 0;
        self.objects.retain(|_| {
            let keep = doomed.binary_search(&index).is_err();
            index += 1;
            keep
        });
        self.selection.clear();
        self.objects_changed();
        true
    }

    pub fn clear(&mut self) {
        if self.objects.is_empty() {
            return;
        }
        self.checkpoint("Clear board");
        self.objects.clear();
        self.objects_changed();
        self.selection.clear();
        self.transform = None;
    }

    pub fn reset(&mut self) {
        self.objects.clear();
        self.objects_changed();
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.history_revision += 1;
        self.selection.clear();
        self.transform = None;
        self.edit_open = false;
        self.gesture = Gesture::Idle;
        self.pan = Vector2::ZERO;
        self.zoom = 1.0;
        self.anim = None;
    }

    pub fn is_empty(&self) -> bool {
        self.objects.is_empty()
    }


    /// Topmost object under `world`.
    pub fn hit_test(&self, world: Vector2, tolerance: f32) -> Option<usize> {
        let area = BoundingBox::from_vectors(world, world).inflate(Vector2::new(tolerance * 2.0, tolerance * 2.0));
        self.candidates(area)
            .into_iter()
            .rev()
            .find(|i| self.objects[*i].hit_test(world, tolerance))
    }

    pub fn selection(&self) -> &[usize] {
        &self.selection
    }

    pub fn is_selected(&self, index: usize) -> bool {
        self.selection.binary_search(&index).is_ok()
    }

    pub fn clear_selection(&mut self) {
        self.selection.clear();
    }

    pub fn select_only(&mut self, index: usize) {
        self.selection.clear();
        if index < self.objects.len() {
            self.selection.push(index);
        }
    }

    pub fn toggle_selected(&mut self, index: usize) {
        if index >= self.objects.len() {
            return;
        }
        match self.selection.binary_search(&index) {
            Ok(position) => {
                self.selection.remove(position);
            }
            Err(position) => self.selection.insert(position, index),
        }
    }

    pub fn select_all(&mut self) {
        self.selection = (0..self.objects.len()).collect();
    }

    pub fn select_in_rect(&mut self, rect: BoundingBox, base: &[usize]) {
        let mut selection: Vec<usize> = base.iter().copied().filter(|i| *i < self.objects.len()).collect();
        let already: std::collections::HashSet<usize> = selection.iter().copied().collect();
        for index in self.candidates(rect) {
            if self.objects[index].bounds().intersects(rect) && !already.contains(&index) {
                selection.push(index);
            }
        }
        selection.sort_unstable();
        self.selection = selection;
    }

    pub fn selection_bounds(&self) -> Option<BoundingBox> {
        self.selection
            .iter()
            .filter_map(|i| self.objects.get(*i))
            .map(|o| o.bounds())
            .reduce(|a, b| a.union(b))
    }

    pub fn selection_geometry_bounds(&self) -> Option<BoundingBox> {
        self.selection
            .iter()
            .filter_map(|i| self.objects.get(*i))
            .map(|o| o.geometry_bounds())
            .reduce(|a, b| a.union(b))
    }

    pub fn selection_frame(&self) -> Option<BoundingBox> {
        let pad = Self::FRAME_PAD_PX / self.zoom;
        self.selection_geometry_bounds()
            .map(|g| g.inflate(Vector2::new(pad * 2.0, pad * 2.0)))
    }

    pub fn selection_info(&self) -> SelectionInfo {
        let mut info = SelectionInfo::default();
        for object in self.selection.iter().filter_map(|i| self.objects.get(*i)) {
            if info.count == 0 {
                info.style = object.style();
            }
            info.count += 1;
            info.caps = info.caps.union(object.capabilities());
        }
        if info.count != 1 {
            info.caps.edit = EditKind::None;
        }
        info
    }

    pub fn delete_selected(&mut self) -> bool {
        if self.selection.is_empty() {
            return false;
        }
        self.checkpoint(if self.selection.len() == 1 { "Delete object" } else { "Delete objects" });
        let mut index = 0;
        let selection = std::mem::take(&mut self.selection);
        self.objects.retain(|_| {
            let keep = selection.binary_search(&index).is_err();
            index += 1;
            keep
        });
        self.objects_changed();
        self.transform = None;
        true
    }

    pub fn select_indices(&mut self, mut indices: Vec<usize>) {
        indices.retain(|i| *i < self.objects.len());
        indices.sort_unstable();
        indices.dedup();
        self.selection = indices;
    }

    pub fn restyle_object(
        &mut self,
        index: usize,
        label: &str,
        edit: impl Fn(&mut ObjectStyle, &Capabilities),
    ) -> bool {
        let Some(object) = self.objects.get(index) else { return false };
        let capabilities = object.capabilities();
        let before = object.style();
        let mut after = before;
        edit(&mut after, &capabilities);
        if after == before {
            return false;
        }
        let restyled = object.with_style(after);
        self.checkpoint(label);
        self.objects[index] = restyled;
        self.object_touched(index);
        true
    }


    fn selected_originals(&self) -> Vec<(usize, ObjectRef)> {
        self.selection
            .iter()
            .filter_map(|i| self.objects.get(*i).map(|o| (*i, o.clone())))
            .collect()
    }

    pub fn begin_move(&mut self, origin: Vector2) {
        if !self.selection.is_empty() {
            self.transform = Some(Transform::Move { originals: self.selected_originals(), origin });
        }
    }

    pub fn handle_at(&self, world: Vector2) -> Option<Handle> {
        let frame = self.selection_frame()?;
        let reach = Self::HANDLE_HIT_PX / self.zoom;
        Handle::ALL
            .into_iter()
            .find(|h| h.position(frame).distance(world) <= reach)
    }

    pub fn begin_resize_at(&mut self, world: Vector2) -> bool {
        let (Some(handle), Some(frame), Some(from)) =
            (self.handle_at(world), self.selection_frame(), self.selection_geometry_bounds())
        else {
            return false;
        };
        self.transform = Some(Transform::Resize {
            originals: self.selected_originals(),
            from,
            handle,
            pad: Self::FRAME_PAD_PX / self.zoom,
            grab_offset: world - handle.position(frame),
        });
        true
    }

    pub fn rotate_handle(&self) -> Option<Vector2> {
        let frame = self.selection_frame()?;
        Some(Vector2::new(
            (frame.x0 + frame.x1) * 0.5,
            frame.y0 - Self::ROTATE_OFFSET_PX / self.zoom,
        ))
    }

    pub fn begin_rotate_at(&mut self, world: Vector2) -> bool {
        let (Some(handle), Some(bounds)) = (self.rotate_handle(), self.selection_geometry_bounds()) else {
            return false;
        };
        if handle.distance(world) > Self::HANDLE_HIT_PX / self.zoom {
            return false;
        }
        let center = bounds.center();
        let offset = world - center;
        self.transform = Some(Transform::Rotate {
            originals: self.selected_originals(),
            center,
            start_angle: offset.y.atan2(offset.x),
        });
        true
    }

    pub fn rotate_selection(&mut self, angle: f32) -> bool {
        let Some(bounds) = self.selection_geometry_bounds() else { return false };
        let center = bounds.center();
        self.checkpoint("Rotate");
        for index in self.selection.clone() {
            let rotated = self.objects.get(index).map(|o| o.rotated(angle, center));
            if let Some(rotated) = rotated {
                self.objects[index] = rotated;
                self.object_touched(index);
            }
        }
        true
    }

    pub fn is_transforming(&self) -> bool {
        self.transform.is_some()
    }

    pub fn update_transform(&mut self, world: Vector2, snap: bool) -> bool {
        let (label, replacements): (&str, Vec<(usize, ObjectRef)>) = match &self.transform {
            None => return false,
            Some(Transform::Move { originals, origin }) => {
                let delta = world - *origin;
                if delta.magnitude_squared() == 0.0 {
                    return false;
                }
                ("Move", originals.iter().map(|(i, o)| (*i, o.translated(delta))).collect())
            }
            Some(Transform::Resize { originals, from, handle, pad, grab_offset }) => {
                let target = world - *grab_offset;
                let (ax, ay) = handle.axes();
                let mut to = *from;
                if ax < 0 {
                    to.x0 = (target.x + pad).min(from.x1 - Self::MIN_SIZE);
                } else if ax > 0 {
                    to.x1 = (target.x - pad).max(from.x0 + Self::MIN_SIZE);
                }
                if ay < 0 {
                    to.y0 = (target.y + pad).min(from.y1 - Self::MIN_SIZE);
                } else if ay > 0 {
                    to.y1 = (target.y - pad).max(from.y0 + Self::MIN_SIZE);
                }
                ("Resize", originals.iter().map(|(i, o)| (*i, o.resized(*from, to))).collect())
            }
            Some(Transform::Rotate { originals, center, start_angle }) => {
                let offset = world - *center;
                let mut angle = offset.y.atan2(offset.x) - *start_angle;
                if snap {
                    let step = 15f32.to_radians();
                    angle = (angle / step).round() * step;
                }
                if angle.abs() < 1e-6 {
                    return false;
                }
                ("Rotate", originals.iter().map(|(i, o)| (*i, o.rotated(angle, *center))).collect())
            }
        };
        self.checkpoint_once(label);
        for (index, object) in replacements {
            if index < self.objects.len() {
                self.objects[index] = object;
                self.object_touched(index);
            }
        }
        true
    }

    pub fn end_transform(&mut self) {
        self.transform = None;
    }

    pub fn nudge_selection(&mut self, delta: Vector2) -> bool {
        if self.selection.is_empty() {
            return false;
        }
        self.checkpoint_once("Nudge");
        for index in self.selection.clone() {
            let moved = self.objects.get(index).map(|o| o.translated(delta));
            if let Some(moved) = moved {
                self.objects[index] = moved;
                self.object_touched(index);
            }
        }
        true
    }

    pub fn edit_style(&mut self, edit: impl Fn(&mut ObjectStyle)) -> bool {
        let mut changes: Vec<(usize, ObjectRef)> = Vec::new();
        for &index in &self.selection {
            if let Some(object) = self.objects.get(index) {
                let before = object.style();
                let mut after = before;
                edit(&mut after);
                if after != before {
                    changes.push((index, object.with_style(after)));
                }
            }
        }
        if changes.is_empty() {
            return false;
        }
        self.checkpoint_once("Change style");
        for (index, object) in changes {
            self.objects[index] = object;
            self.object_touched(index);
        }
        true
    }

    pub fn bring_to_front(&mut self) {
        self.reorder(true, "Bring to front");
    }

    pub fn send_to_back(&mut self) {
        self.reorder(false, "Send to back");
    }

    fn reorder(&mut self, to_front: bool, label: &str) {
        if self.selection.is_empty() {
            return;
        }
        self.checkpoint(label);
        let old = std::mem::take(&mut self.objects);
        let mut picked = Vec::new();
        let mut rest = Vec::new();
        for (index, object) in old.into_iter().enumerate() {
            if self.selection.binary_search(&index).is_ok() {
                picked.push(object);
            } else {
                rest.push(object);
            }
        }
        let picked_count = picked.len();
        let rest_count = rest.len();
        if to_front {
            rest.extend(picked);
            self.objects = rest;
            self.objects_changed();
            self.selection = (rest_count..rest_count + picked_count).collect();
        } else {
            picked.extend(rest);
            self.objects = picked;
            self.objects_changed();
            self.selection = (0..picked_count).collect();
        }
    }

    pub fn has_clipboard(&self) -> bool {
        !self.clipboard.is_empty()
    }

    pub fn copy_selection(&mut self) {
        if self.selection.is_empty() {
            return;
        }
        self.clipboard = self.selected_originals().into_iter().map(|(_, o)| o).collect();
        self.paste_count = 0;
    }

    pub fn cut_selection(&mut self) {
        self.copy_selection();
        self.delete_selected();
    }

    fn add_copies(&mut self, copies: Vec<ObjectRef>, label: &str) {
        if copies.is_empty() {
            return;
        }
        self.checkpoint(label);
        let start = self.objects.len();
        let count = copies.len();
        self.objects.extend(copies.into_iter().map(|c| c.with_id(Self::fresh_id())));
        self.objects_changed();
        self.selection = (start..start + count).collect();
    }

    /// Pastes the clipboard, each paste a little further down-right.
    pub fn paste(&mut self) {
        self.paste_count += 1;
        let offset = Vector2::new(20.0, 20.0) * self.paste_count as f32;
        let copies = self.clipboard.iter().map(|o| o.translated(offset)).collect();
        self.add_copies(copies, "Paste");
    }

    pub fn duplicate_selection(&mut self) {
        let offset = Vector2::new(20.0, 20.0);
        let copies = self
            .selected_originals()
            .into_iter()
            .map(|(_, o)| o.translated(offset))
            .collect();
        self.add_copies(copies, "Duplicate");
    }


    pub fn save_macro(&mut self, slot: usize) -> bool {
        let Some(bounds) = self.selection_geometry_bounds() else { return false };
        if slot >= MACRO_SLOTS {
            return false;
        }
        let center = bounds.center();
        let objects: Vec<ObjectRef> = self
            .selected_originals()
            .into_iter()
            .map(|(_, o)| o.translated(-center).with_id(0))
            .collect();
        let name = self.macros[slot].as_ref().map(|m| m.name.clone()).unwrap_or_default();
        self.macros[slot] = Some(Macro { name, objects });
        true
    }

    pub fn delete_macro(&mut self, slot: usize) {
        if slot < MACRO_SLOTS {
            self.macros[slot] = None;
        }
    }

    pub fn rename_macro(&mut self, slot: usize, name: &str) {
        if let Some(Some(m)) = self.macros.get_mut(slot) {
            m.name = name.chars().filter(|c| !matches!(c, '|' | '\n' | '\r')).take(24).collect();
        }
    }

    pub fn paste_macro(&mut self, slot: usize, at: Vector2) -> bool {
        let Some(Some(m)) = self.macros.get(slot) else { return false };
        let copies: Vec<ObjectRef> = m.objects.iter().map(|o| o.translated(at)).collect();
        if copies.is_empty() {
            return false;
        }
        self.add_copies(copies, "Paste macro");
        true
    }

    pub fn macros_info(&self) -> Vec<MacroInfo> {
        self.macros
            .iter()
            .map(|m| match m {
                Some(m) => MacroInfo { name: m.name.clone(), count: m.objects.len() },
                None => MacroInfo::default(),
            })
            .collect()
    }

    pub fn macros_to_bytes(&self) -> Vec<u8> {
        let mut w = Writer::new();
        w.raw(MACRO_MAGIC);
        w.u8(self.macros.iter().filter(|m| m.is_some()).count() as u8);
        for (slot, m) in self.macros.iter().enumerate() {
            if let Some(m) = m {
                w.u8(slot as u8);
                w.str(&m.name);
                w.u32(m.objects.len() as u32);
                for object in &m.objects {
                    w.raw(&objects::encode(object));
                }
            }
        }
        w.buf
    }

    pub fn load_macros_bytes(&mut self, data: &[u8]) {
        let mut slots: Vec<Option<Macro>> = vec![None; MACRO_SLOTS];
        let mut r = Reader::new(data);
        let ok = (|| -> Option<()> {
            if r.take(4)? != MACRO_MAGIC.as_slice() {
                return None;
            }
            let occupied = r.u8()?;
            for _ in 0..occupied {
                let slot = r.u8()? as usize;
                let name = r.str()?;
                let count = r.u32()?;
                let mut objects_list = Vec::new();
                for _ in 0..count {
                    match objects::read_record(&mut r)? {
                        Some(object) => objects_list.push(object),
                        None => {}
                    }
                }
                if slot < MACRO_SLOTS {
                    slots[slot] = Some(Macro { name, objects: objects_list });
                }
            }
            Some(())
        })();
        if ok.is_some() {
            self.macros = slots;
        }
    }

    pub fn load_macros_legacy_text(&mut self, text: &str) {
        let mut slots: Vec<Option<Macro>> = vec![None; MACRO_SLOTS];
        let mut current: Option<usize> = None;
        for line in text.lines() {
            if let Some(header) = line.strip_prefix("@macro|") {
                let (slot, name) = header.split_once('|').unwrap_or((header, ""));
                current = slot.parse::<usize>().ok().filter(|s| *s < MACRO_SLOTS);
                if let Some(s) = current {
                    slots[s] = Some(Macro { name: name.to_string(), objects: Vec::new() });
                }
            } else if let (Some(s), Some(object)) = (current, objects::deserialize_legacy(line)) {
                if let Some(m) = slots[s].as_mut() {
                    m.objects.push(object);
                }
            }
        }
        self.macros = slots;
    }


    pub fn undo(&mut self) -> bool {
        match self.undo_stack.pop() {
            Some(entry) => {
                let current = std::mem::replace(&mut self.objects, entry.objects);
                self.redo_stack.push(HistoryEntry { label: entry.label, objects: current });
                self.after_history_jump();
                true
            }
            None => false,
        }
    }

    pub fn redo(&mut self) -> bool {
        match self.redo_stack.pop() {
            Some(entry) => {
                let current = std::mem::replace(&mut self.objects, entry.objects);
                self.undo_stack.push(HistoryEntry { label: entry.label, objects: current });
                self.after_history_jump();
                true
            }
            None => false,
        }
    }

    fn after_history_jump(&mut self) {
        self.objects_changed();
        self.selection.clear();
        self.transform = None;
        self.edit_open = false;
        self.history_revision += 1;
    }

    pub fn history_revision(&self) -> u64 {
        self.history_revision
    }

    const HISTORY_SHOWN: usize = 60;

    pub fn history_info(&self) -> HistoryInfo {
        HistoryInfo {
            revision: self.history_revision,
            undo_total: self.undo_stack.len(),
            undo: self.undo_stack.iter().rev().take(Self::HISTORY_SHOWN).map(|e| e.label.clone()).collect(),
            redo: self.redo_stack.iter().rev().take(Self::HISTORY_SHOWN).map(|e| e.label.clone()).collect(),
        }
    }

    pub fn undo_len(&self) -> usize {
        self.undo_stack.len()
    }


    pub fn object_ids(&self) -> Vec<(u64, usize)> {
        self.objects
            .iter()
            .map(|o| (o.id(), Rc::as_ptr(o) as *const () as usize))
            .collect()
    }

    pub fn object_by_id(&self, id: u64) -> Option<&ObjectRef> {
        self.objects.iter().find(|o| o.id() == id)
    }

    fn selected_ids(&self) -> Vec<u64> {
        self.selection
            .iter()
            .filter_map(|i| self.objects.get(*i).map(|o| o.id()))
            .collect()
    }

    fn restore_selection(&mut self, ids: &[u64]) {
        let mut selection: Vec<usize> = self
            .objects
            .iter()
            .enumerate()
            .filter(|(_, o)| ids.contains(&o.id()))
            .map(|(i, _)| i)
            .collect();
        selection.sort_unstable();
        self.selection = selection;
    }

    pub fn remote_upsert(&mut self, object: ObjectRef) -> bool {
        let id = object.id();
        let selected = self.selected_ids();
        let position = self.objects.iter().position(|o| o.id() == id);
        let inserted = position.is_none();
        match position {
            Some(i) => {
                self.objects[i] = object.clone();
                self.object_touched(i);
            }
            None => {
                self.objects.push(object.clone());
                self.objects_changed();
            }
        }
        for entry in self.undo_stack.iter_mut().chain(self.redo_stack.iter_mut()) {
            match entry.objects.iter().position(|o| o.id() == id) {
                Some(i) => entry.objects[i] = object.clone(),
                None => entry.objects.push(object.clone()),
            }
        }
        self.restore_selection(&selected);
        inserted
    }

    pub fn remote_remove(&mut self, id: u64) -> bool {
        let selected = self.selected_ids();
        let before = self.objects.len();
        self.objects.retain(|o| o.id() != id);
        for entry in self.undo_stack.iter_mut().chain(self.redo_stack.iter_mut()) {
            entry.objects.retain(|o| o.id() != id);
        }
        let removed = self.objects.len() != before;
        if removed {
            self.objects_changed();
            self.restore_selection(&selected);
            self.transform = None;
        }
        removed
    }

    pub fn remote_reorder(&mut self, order: &[u64]) {
        let selected = self.selected_ids();
        let mut by_id: HashMap<u64, ObjectRef> = self.objects.iter().map(|o| (o.id(), o.clone())).collect();
        let mut sorted: Vec<ObjectRef> = Vec::with_capacity(self.objects.len());
        for id in order {
            if let Some(object) = by_id.remove(id) {
                sorted.push(object);
            }
        }
        for object in &self.objects {
            if by_id.contains_key(&object.id()) {
                sorted.push(object.clone());
            }
        }
        self.objects = sorted;
        self.objects_changed();
        self.restore_selection(&selected);
        self.transform = None;
    }

    pub fn to_sync_bytes(&self) -> Vec<u8> {
        let mut w = Writer::new();
        w.raw(SYNC_MAGIC);
        w.u32(self.objects.len() as u32);
        for object in &self.objects {
            w.u64(object.id());
            w.raw(&objects::encode(object));
        }
        w.buf
    }

    pub fn load_sync_bytes(&mut self, data: &[u8]) -> bool {
        let mut r = Reader::new(data);
        if r.take(4) != Some(SYNC_MAGIC.as_slice()) {
            return false;
        }
        let Some(count) = r.u32() else { return false };
        let mut loaded = Vec::new();
        for _ in 0..count {
            let Some(id) = r.u64() else { break };
            match objects::read_record(&mut r) {
                Some(Some(object)) => loaded.push(object.with_id(id)),
                Some(None) => {}
                None => break,
            }
        }
        self.objects = loaded;
        self.objects_changed();
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.history_revision += 1;
        self.selection.clear();
        self.transform = None;
        self.edit_open = false;
        true
    }


    pub fn to_binary(&self) -> Vec<u8> {
        let mut w = Writer::new();
        w.raw(BOARD_MAGIC);
        w.u16(FORMAT_VERSION);
        w.u16(0);
        w.u32(self.objects.len() as u32);
        for object in &self.objects {
            w.raw(&objects::encode(object));
        }
        w.buf
    }

    pub fn is_binary_board(data: &[u8]) -> bool {
        data.starts_with(BOARD_MAGIC)
    }

    pub fn load_binary(&mut self, data: &[u8]) -> bool {
        let Some(loaded) = Self::parse_binary(data) else { return false };
        self.reset();
        self.objects = loaded.into_iter().map(|o| o.with_id(Self::fresh_id())).collect();
        self.objects_changed();
        true
    }

    fn parse_binary(data: &[u8]) -> Option<Vec<ObjectRef>> {
        let mut r = Reader::new(data);
        if r.take(4)? != BOARD_MAGIC.as_slice() {
            return None;
        }
        if r.u16()? > FORMAT_VERSION {
            return None;
        }
        r.u16()?;
        let count = r.u32()?;
        let mut loaded = Vec::new();
        for _ in 0..count {
            match objects::read_record(&mut r) {
                Some(Some(object)) => loaded.push(object),
                Some(None) => {}
                None => break,
            }
        }
        Some(loaded)
    }

    pub fn load_legacy_text(&mut self, text: &str) -> bool {
        let mut lines = text.lines();
        if lines.next().map(str::trim) != Some("whiteboard-v1") {
            return false;
        }
        self.reset();
        self.objects = lines
            .filter_map(objects::deserialize_legacy)
            .map(|o| o.with_id(Self::fresh_id()))
            .collect();
        self.objects_changed();
        true
    }
}

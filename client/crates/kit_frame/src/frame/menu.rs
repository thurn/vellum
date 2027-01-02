//! Menu faces replace only their own box paint. The ordinary draw records
//! between faces include labels, icons and checks. They keep tree order, so
//! the next popup covers the lettering of a row beneath it. A modal overlay
//! opens a new sheet of faces, which stands above every face written before it.

use std::ops::Range;

use glam::Vec2;
use kit_base::geometry::Rect;
use kit_base::paint::MenuSurface;
use kit_base::tokens::size;

use super::{Band, ElementId, Frame, FrameBuilder, Role, StateBits, index};

/// Light cast by the active pointer, touch or navigation focus.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MenuLight {
    /// Logical window points, with the origin at the top left.
    pub position: Vec2,
    /// From zero to one. Contact gives the strongest light.
    pub intensity: f32,
}

/// A ring of light that spreads across a control's face from where a press landed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MenuRipple {
    /// Logical window points, with the origin at the top left.
    pub origin: Vec2,
    /// From zero as the press lands to one as the light fades out.
    pub progress: f32,
}

/// A material on the front-facing menu plane. Distances are in logical points.
/// The resolved element keeps the hit rectangle independently of elevation.
#[derive(Clone, Debug, PartialEq)]
pub struct MenuFace {
    pub id: ElementId,
    pub material: MenuSurface,
    pub rect: Rect,
    pub clip: Option<Rect>,
    pub radius: f32,
    /// Display pixels per logical point before any renderer downsampling.
    pub scale: f32,
    pub opacity: f32,
    pub elevation: f32,
    /// The light spreading from the latest press, while it lasts.
    pub ripple: Option<MenuRipple>,
    /// True for a text field (`Role::Field`). It takes focus and shows a caret when pressed, so
    /// it plays no press ripple, unlike the dropdowns and sliders that share its surface.
    pub text_entry: bool,
    pub state: StateBits,
    /// True for a face recorded from an element that floats over the table with no menu card, so
    /// no panel face lies under it.
    pub bare: bool,
    pub focus_visible: bool,
    pub band: Band,
    /// The sheet the face lies on: 0 for the screen, and one more for each modal overlay
    /// written over it, such as the Report bug window (`FrameBuilder::open_menu_sheet`). A face
    /// never shares a draw call with a face of an earlier sheet, and it stands above them all.
    pub sheet: u16,
    /// The ordinary box draws that a renderer with menu lighting replaces.
    /// This interval never includes the element's content.
    pub paint: Range<u32>,
}

/// A contiguous part of the layer. A renderer can use the fallback records
/// for any face whose material it does not yet support.
#[derive(Clone, Debug, PartialEq)]
pub enum MenuPaint<'a> {
    Records(Range<u32>),
    Face(&'a MenuFace),
}

impl Frame {
    /// Walk a layer in paint order without copying the draw list. If a pass
    /// boundary cuts a face in half, keep the original paint on both sides.
    pub fn menu_paint(&self, range: Range<u32>) -> impl Iterator<Item = MenuPaint<'_>> {
        let mut at = range.start;
        let end = range.end;
        let mut faces = self
            .menu_faces
            .iter()
            .filter(move |face| face.paint.start >= range.start && face.paint.end <= end)
            .peekable();
        std::iter::from_fn(move || {
            if at >= end {
                return None;
            }
            let until = faces.peek().map_or(end, |face| face.paint.start);
            if at < until {
                let records = at..until;
                at = until;
                return Some(MenuPaint::Records(records));
            }
            let face = faces.next()?;
            at = face.paint.end;
            Some(MenuPaint::Face(face))
        })
    }
}

/// The highest seat a modal sheet starts at, in logical points. The Enhanced shadow map holds
/// heights up to 32 points, so a popup's buttons on a sheet this high still fit.
const MAX_FLOOR: f32 = 20.0;

impl Frame {
    /// The height in logical points that each menu face stands on, in the order of
    /// `menu_faces`: its elevation is added to it. A popup's children rise from the list
    /// surface, and the list itself sits above the page and casts onto any rows it overlaps. A
    /// modal sheet (`MenuFace::sheet`) starts above the highest face beneath it, so no control
    /// of the screen behind casts a shadow onto the sheet's own.
    pub fn menu_seats(&self) -> impl Iterator<Item = f32> + '_ {
        let (mut seat, mut floor, mut top, mut sheet) = (0.0, 0.0, 0.0_f32, 0);
        self.menu_faces.iter().map(move |face| {
            if face.sheet != sheet {
                (sheet, floor) = (face.sheet, top.min(MAX_FLOOR));
                seat = floor;
            }
            if matches!(face.material, MenuSurface::Panel | MenuSurface::Popup) {
                seat = floor;
            }
            let at = seat;
            top = top.max(at + face.elevation);
            if face.material == MenuSurface::Popup {
                seat = floor + face.elevation;
            }
            at
        })
    }
}

impl FrameBuilder<'_> {
    /// Sample depth and reflections after layout has written the menu.
    pub fn menu_faces_mut(&mut self) -> &mut [MenuFace] {
        &mut self.frame.menu_faces
    }

    /// Navigation follows the current layout even when a control has no
    /// raised material of its own, for instance a row containing a checkbox.
    #[must_use]
    pub fn menu_center(&self, id: ElementId) -> Option<Vec2> {
        let node = self.frame.resolved.iter().find(|node| node.id == id)?;
        Some(node.corners.iter().copied().sum::<Vec2>() / 4.0)
    }

    /// The bounds of every control a press can reach, in logical window points.
    pub fn control_bounds(&self) -> impl Iterator<Item = Rect> + '_ {
        self.frame
            .resolved
            .iter()
            .filter(|node| node.interactive && !node.state.has(StateBits::PASSES))
            .map(|node| {
                let [low, high] = node.corners.iter().fold(
                    [Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)],
                    |[low, high], &corner| [low.min(corner), high.max(corner)],
                );
                Rect {
                    x: low.x,
                    y: low.y,
                    width: high.x - low.x,
                    height: high.y - low.y,
                }
            })
    }

    /// Set the local light once for all surfaces in this frame.
    pub fn menu_light(&mut self, light: MenuLight) {
        self.frame.menu_light = Some(light);
    }

    /// Set the elapsed menu clock in seconds for shader-driven menu surfaces.
    pub fn menu_time(&mut self, time: f32) {
        self.frame.menu_time = time;
    }

    /// Starts a new sheet of menu faces for a modal overlay. The overlay's own box paint, such
    /// as a flat panel, is not a face, so without the sheet the faces written after it would
    /// batch with the screen's faces beneath it and draw under that paint, and the screen's
    /// raised buttons would cast shadows onto the overlay's controls.
    pub fn open_menu_sheet(&mut self) {
        self.menu_sheet = self.menu_sheet.saturating_add(1);
    }

    /// Record an opted-in box while retaining the existing fallback paint.
    /// The following text and child records are written outside this call.
    pub fn menu_face(
        &mut self,
        material: MenuSurface,
        rect: Rect,
        radius: f32,
        scale: f32,
        (focus_visible, bare): (bool, bool),
        paint: impl FnOnce(&mut Self),
    ) {
        let owner = self.owner;
        let start = index(self.frame.draws.len());
        paint(self);
        let end = index(self.frame.draws.len());
        let Some(node) = self.frame.resolved.get(owner as usize) else {
            return;
        };
        if start == end || node.opacity <= 0.0 || rect.width <= 0.0 || rect.height <= 0.0 {
            return;
        }
        let elevation = match material {
            MenuSurface::Panel => 0.0,
            MenuSurface::Field => size::FIELD_DEPTH,
            MenuSurface::Button => size::BUTTON_DEPTH,
            MenuSurface::Popup => size::POPUP_DEPTH,
        };
        self.frame.menu_faces.push(MenuFace {
            id: node.id,
            material,
            rect,
            clip: node.clip,
            radius,
            scale,
            opacity: node.opacity,
            elevation,
            ripple: None,
            text_entry: node.role == Role::Field,
            state: node.state,
            bare,
            focus_visible: focus_visible && node.state.has(StateBits::FOCUSED),
            band: self.layer_band,
            sheet: self.menu_sheet,
            paint: start..end,
        });
    }
}

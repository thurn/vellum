//! A frame that holds only an overlay, drawn over the frame held beneath it (`Frame::under`), as
//! the Report bug window is drawn over the screen that was showing when it opened. This test
//! isolates the renderer's `render_over_under` pass on a minimal synthetic frame; `vellum_pictures`
//! covers the same path end-to-end through `just client png --do`.

use glam::{Mat4, Vec2};
use kit_base::atlas::Tier;
use kit_base::geometry::Rect;
use kit_base::paint::MenuSurface;
use kit_frame::frame::{
    Band, ElementId, Frame, FrameBuilder, MenuLight, NameRef, Place, Resolved, Role, StateBits,
};
use vellum_render::Target;

use super::enhanced::{enhanced, within};
use super::render::{Picture, rectangle};

/// The target's size in pixels, which is also its size in logical points.
const SIZE: u32 = 200;

/// The Report bug window's text field, in logical points.
const FIELD: Rect = Rect {
    x: 30.0,
    y: 60.0,
    width: 140.0,
    height: 110.0,
};

/// A raised button of the screen beneath, as the main menu's Single Player button lies under
/// the lower half of the field.
const UNDER_FIELD: Rect = Rect {
    x: 30.0,
    y: 110.0,
    width: 140.0,
    height: 60.0,
};

/// The same button, away from the field.
const AWAY: Rect = Rect {
    x: 170.0,
    y: 4.0,
    width: 26.0,
    height: 20.0,
};

/// Writes a menu face of `material` over `rect`, owned by a new element.
fn face(builder: &mut FrameBuilder, id: u32, role: Role, material: MenuSurface, rect: Rect) {
    let corners = [
        Vec2::new(rect.x, rect.y),
        Vec2::new(rect.right(), rect.y),
        Vec2::new(rect.right(), rect.bottom()),
        Vec2::new(rect.x, rect.bottom()),
    ];
    builder.resolved(
        "",
        Resolved {
            id: ElementId(id),
            parent: u32::MAX,
            role,
            name: NameRef::default(),
            place: Place::Layer,
            pose: None,
            corners,
            depth: 0.0,
            opacity: 1.0,
            clip: None,
            interactive: true,
            state: StateBits::default(),
            face: None,
            count: 0,
            annotations: Default::default(),
        },
    );
    // The face replaces this record, its fallback paint.
    let paint = rectangle(Vec2::ZERO, Vec2::splat(10.0), 500.0, [90, 90, 90]);
    builder.menu_face(material, rect, 8.0, 1.0, (false, false), |builder| {
        builder.draw(Band::Layer, paint);
    });
}

/// Starts a frame lit by the pointer at the field's top left, as when the player clicks into
/// it.
fn begin(frame: &mut Frame) -> FrameBuilder<'_> {
    let mut builder = FrameBuilder::new(frame, Tier::Enhanced, crate::card());
    builder.camera(Mat4::IDENTITY);
    builder.menu_light(MenuLight {
        position: Vec2::new(60.0, 70.0),
        intensity: 1.0,
    });
    builder
}

/// The field drawn over a held frame whose only control is a raised button at `button`.
fn field_over(button: Rect) -> Picture {
    let mut renderer = enhanced();
    let mut held = Frame::with_capacity(0, 4, 0);
    let mut builder = begin(&mut held);
    face(&mut builder, 1, Role::Button, MenuSurface::Button, button);
    builder.finish();
    let mut frame = Frame::with_capacity(0, 8, 0);
    frame.under = Some(Box::new(held.clone()));
    let mut builder = begin(&mut frame);
    face(&mut builder, 1, Role::Button, MenuSurface::Button, button);
    builder.open_menu_sheet();
    let from = builder.pushed();
    face(&mut builder, 2, Role::Field, MenuSurface::Field, FIELD);
    builder.over_under(from);
    let frame = builder.finish();
    assert!(frame.over_under(), "the frame holds only the field");
    let mut target = Target::offscreen(&renderer, SIZE, SIZE);
    renderer.render(frame, &mut target);
    Picture {
        pixels: renderer.read(&target),
        width: SIZE,
    }
}

/// The overlay's faces are shaded by their own shadow map. They once read the one the held
/// frame had just cast, so the main menu's Single Player button laid a dark rounded rectangle
/// across the Report bug window's text field.
#[test]
fn a_held_button_casts_no_shadow_onto_the_field_drawn_over_it() {
    let (over, clear) = (field_over(UNDER_FIELD), field_over(AWAY));
    // Six points inside its edge, past the border, the field is opaque, so what lies beneath it
    // cannot show through.
    for y in (FIELD.y as u32 + 6)..(FIELD.y + FIELD.height) as u32 - 6 {
        for x in (FIELD.x as u32 + 6)..(FIELD.x + FIELD.width) as u32 - 6 {
            let (found, expected) = (over.at(x, y), clear.at(x, y));
            assert!(
                within(found, expected, 4),
                "at ({x}, {y}) the field over the button is {found:?}, and {expected:?} away from it"
            );
        }
    }
}

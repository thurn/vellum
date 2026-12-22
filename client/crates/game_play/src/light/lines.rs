//! Adapts a script arrow to the toolkit's screen-space curves.

use glam::Vec2;
use kit_base::data::light::Light;
use kit_base::geometry::Window;
use kit_fx::lines::{self, AimShape, Shape};
use vellum_protocol::script::Arrow;

pub use kit_fx::lines::{End, along, cubic};

/// The quadratic curve for a script arrow between its two screen bounds.
#[must_use]
pub fn way_of(
    light: &Light,
    arrow: Arrow,
    from: End,
    to: End,
    sag: Option<f32>,
) -> Option<[Vec2; 3]> {
    let shape = match arrow {
        Arrow::Attack | Arrow::Block => Shape::Straight,
        Arrow::Source => Shape::Hanging,
        Arrow::FriendlyTarget | Arrow::HostileTarget => Shape::Arched,
    };
    lines::way_of(light, shape, from, to, sag)
}

/// Arena's targeting arc crests about 3% down the window, above the hovered card's
/// preview on either side of the target (`SswBO8aOOgc 57:50.5`, `gIhJjyoJ0_M 57:41`).
/// Attack previews bow slightly (`SswBO8aOOgc 33:32.2`). Block previews go directly
/// to the pointer (`IEXcjBn3BXk 22:20.8`).
pub(super) fn aim_way(
    light: &Light,
    arrow: Arrow,
    from: End,
    pointer: Vec2,
    window: Window,
) -> Option<[Vec2; 3]> {
    let shape = match arrow {
        Arrow::Block => AimShape::Straight,
        Arrow::Attack => AimShape::Bowed(0.65),
        Arrow::HostileTarget | Arrow::FriendlyTarget => {
            let safe = window.safe_rect();
            AimShape::Arched {
                top: safe.y + 0.03 * safe.height,
            }
        }
        Arrow::Source => AimShape::Bowed(1.25),
    };
    lines::aim_way(light, shape, from, pointer)
}

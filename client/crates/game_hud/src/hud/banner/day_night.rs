//! The sun or the moon that opens over the middle of the table when it becomes day or night.
//!
//! In Arena the picture grows in over the permanents in about 0.2 s, stays while the game goes
//! on under it, and fades, about 2 s in all (`woCWwYZ7hcs` 36:45 for day, and 40:11.5 to 40:13.4
//! for night). Vellum shows it for a change between two views at rest, so a game that is opened
//! or restored while it is already night shows none.
//!
//! It only marks the moment. It waits for a banner such as "Your Turn" to go, since night falls
//! as a turn begins, and it ends early where a prompt's words stand in its place, as the phone's
//! do.

use game_table::table::HudAnchor;
use glam::Vec2;
use kit_base::data::hud::DayNightStyle;
use kit_base::geometry::Rect;
use kit_base::pose::Curve;
use kit_ui::element::{Element, floats};
use kit_ui::layout::{FloatLook, Layer};
use vellum_protocol::protocol::{DayNight, PlayerView};

use crate::art::day_night::{Size, picture};

/// The change that is being shown.
#[derive(Clone, Copy, Debug)]
struct Change {
    to: DayNight,
    /// When the view at rest first had it, on the frame clock.
    at: u64,
    /// When the picture began to grow in, once it had its place to itself.
    since: Option<u64>,
}

/// What the picture shows now.
#[derive(Debug, Default)]
pub(super) struct Emblem {
    /// Whether there has been a view at rest, and what the last one said it was.
    seen: bool,
    held: Option<DayNight>,
    change: Option<Change>,
    shown: bool,
}

const fn key(time: DayNight) -> u64 {
    time as u64
}

/// Lays the picture for `view` out before it is needed, so that the frame that shows it
/// allocates nothing.
pub(super) fn prepare(layer: &mut Layer, view: &PlayerView) {
    if let Some(time) = view.day_night {
        layer.prepare(floats::DAY_NIGHT, key(time), || emblem(time));
    }
}

fn emblem(time: DayNight) -> Element {
    picture(time, Size::Large).name(match time {
        DayNight::Day => "it becomes day",
        DayNight::Night => "it becomes night",
    })
}

impl Emblem {
    /// Whether the picture is up or waiting for its place, so that every frame must be drawn.
    pub(super) const fn moving(&self) -> bool {
        self.change.is_some()
    }

    /// Shows the picture for the view at rest at `now`. `middle` is the box banners cross.
    pub(super) fn write(
        &mut self,
        layer: &mut Layer,
        view: Option<&PlayerView>,
        (now, visible, reduced_motion): (u64, bool, bool),
        style: DayNightStyle,
        (window, middle): (f32, Rect),
    ) {
        let time = view.and_then(|view| view.day_night);
        if (view.is_some(), time) != (self.seen, self.held) {
            // Only a change from one view of a game to the next is one the player sees happen.
            self.change = time.filter(|_| self.seen).map(|to| Change {
                to,
                at: now,
                since: None,
            });
            (self.seen, self.held) = (view.is_some(), time);
        }
        let scale = (window / style.full_width).clamp(style.least_scale, style.most_scale);
        let look = (self.change.as_mut()).and_then(|change| {
            let size = Size::Large.points() * scale;
            let place = Rect {
                x: middle.x + (middle.width - size.x) / 2.0,
                y: middle.y + (middle.height - size.y) / 2.0,
                width: size.x,
                height: size.y,
            };
            if !visible || layer.screen_text_meets(place) {
                return None;
            }
            if change.since.is_none()
                && [floats::BANNER, floats::STEP_BANNER]
                    .iter()
                    .any(|&id| layer.float_text_meets(id, place))
            {
                let waited = ms(now.saturating_sub(change.at));
                return (waited < style.wait_ms).then_some((change.to, None));
            }
            let since = *change.since.get_or_insert(now);
            let look = style_at(style, ms(now.saturating_sub(since)), scale, reduced_motion)?;
            Some((change.to, Some(look)))
        });
        let Some((to, look)) = look else {
            self.change = None;
            self.hide(layer);
            return;
        };
        let Some(look) = look else {
            self.hide(layer);
            return;
        };
        self.shown = layer.show_prepared(floats::DAY_NIGHT, Some(key(to)));
        layer.anchor_float(
            floats::DAY_NIGHT,
            HudAnchor::Middle.at(Vec2::splat(0.5), Vec2::splat(0.5), Vec2::ZERO),
            look,
        );
    }

    fn hide(&mut self, layer: &mut Layer) {
        if std::mem::take(&mut self.shown) {
            layer.show_prepared(floats::DAY_NIGHT, None);
        }
    }
}

/// `elapsed` nanoseconds in milliseconds.
fn ms(elapsed: u64) -> f32 {
    elapsed as f32 / 1e6
}

/// How the picture looks `elapsed` milliseconds after it began to grow in, or `None` once it has
/// faded. With reduced motion it fades in at its full size.
fn style_at(
    style: DayNightStyle,
    elapsed: f32,
    scale: f32,
    reduced_motion: bool,
) -> Option<FloatLook> {
    let left = style.show_ms - elapsed;
    if left <= 0.0 {
        return None;
    }
    let grown = Curve::EASE_OUT.ease((elapsed / style.grow_ms).min(1.0));
    let from = if reduced_motion {
        1.0
    } else {
        style.from_scale
    };
    Some(FloatLook {
        opacity: grown.min(left / style.fade_ms).clamp(0.0, 1.0),
        scale: scale * (from + (1.0 - from) * grown),
        ..FloatLook::default()
    })
}

//! One-time purple accent callout pointing out how to report a bug, shown the first time a
//! player ever reaches one of their own main phases, in any game.
//!
//! On desktop, the callout sits to the left of the top-right bug icon with a right-pointing
//! caret and says "Something not working? Report a bug!". On phones, where the bug icon lives
//! inside the game menu, it appears near the top of the table and describes the two-finger
//! double-tap gesture. It stays while the player plays, and goes after ten seconds, on a
//! click or tap on it, or when a sheet such as the bug report covers the table. Showing it
//! records `Settings::bug_hint_seen`, so it never shows again.

use glam::Vec2;
use kit_base::data::profiles::{Piece, SlotName};
use kit_base::tokens::{color, gradient, shadow, size, space, type_style};
use kit_frame::frame::Role;
use kit_ui::element::{
    Align, Element, LayerDepth, Presence, Shown, TextAlign, Timing, floats, row, text,
};
use kit_ui::layout::FloatLook;
use kit_ui::widgets::icons;
use vellum_messages::Msg;
use vellum_protocol::protocol::{Side, Status, Step};

use crate::client::{Client, Request};
use app_screens::screens::Screen;

/// Element name of the one-time bug report callout, for tests and locators.
pub const BUG_HINT_NAME: &str = "bug report hint";

/// How long the callout remains visible before dismissing itself (10 s).
pub const BUG_HINT_SHOW_NS: u64 = 10_000_000_000;

/// Space between the desktop callout's pointer box and the bug report icon button.
const CALLOUT_GAP: f32 = 4.0;

/// Vertical padding inside the purple callout pill.
const PILL_PAD_Y: f32 = 8.0;

/// Horizontal padding inside the purple callout pill.
const PILL_PAD_X: f32 = 12.0;

/// Corner radius of the purple callout pill.
const PILL_RADIUS: f32 = 8.0;

/// Border width of the purple callout pill.
const PILL_BORDER: f32 = 1.5;

/// Maximum width of the mobile callout pill so it wraps cleanly on narrow phones.
const MOBILE_MAX_WIDTH: f32 = 280.0;

/// Message sent when the player clicks or taps the callout to dismiss it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Message {
    Dismiss,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Idle,
    /// Callout is mounted and visible; auto-dismisses after `BUG_HINT_SHOW_NS`.
    Showing { since: u64 },
    /// Shown or dismissed permanently.
    Done,
}

/// Client state for the one-time bug report callout.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct BugHint {
    phase: Phase,
    /// Whether the host has delivered the saved settings. Until it has, `bug_hint_seen` is only
    /// a default, and the callout could show to someone who has already seen it.
    pub(super) settings_loaded: bool,
    /// Whether the currently mounted callout points at the corner bug icon rather than
    /// describing the touch gesture.
    mounted_corner: bool,
}

impl BugHint {
    /// Whether the callout is currently visible on screen.
    #[must_use]
    pub(super) fn showing(&self) -> bool {
        matches!(self.phase, Phase::Showing { .. })
    }
}

impl Client {
    /// Whether the game table is unobstructed by sheets, the console, the phone's phase drawer,
    /// a pile viewer, or an inspected companion card.
    fn bug_hint_clear(&self) -> bool {
        self.features.screen == Screen::Game
            && self.features.sheet.is_none()
            && !self.console_open()
            && self.table_shown()
            && !self.features.steps().open
            && self.features.viewer().open().is_none()
            && self.features.companion_inspected.is_none()
    }

    /// Whether the callout should show now: never seen before, with the table settled on a
    /// decision in one of the player's own main phases, and nothing covering the table.
    fn bug_hint_eligible(&self) -> bool {
        if self.settings.bug_hint_seen
            || !self.features.bug_hint.settings_loaded
            || !self.bug_hint_clear()
            || !self.show.settled()
        {
            return false;
        }
        self.show.shown().is_some_and(|update| {
            let view = &update.view;
            view.turn.number > 0
                && view.turn.active == Side::YOU
                && matches!(view.turn.step, Step::PrecombatMain | Step::PostcombatMain)
                && matches!(view.status, Status::Deciding { .. })
        })
    }

    /// Shows the one-time bug report callout once it is due, and moves or removes the one
    /// showing, for `now`.
    pub(super) fn advance_bug_hint(&mut self, now: u64) {
        match self.features.bug_hint.phase {
            Phase::Done => {}
            Phase::Idle => {
                if self.bug_hint_eligible() {
                    self.features.bug_hint.phase = Phase::Showing { since: now };
                    self.mark_bug_hint_seen();
                    self.mount_bug_hint();
                    self.show_gear();
                }
            }
            Phase::Showing { since } => {
                // While showing, `settings.bug_hint_seen` is already true, so check the live
                // screen conditions directly rather than `bug_hint_eligible()`.
                let still_valid =
                    self.bug_hint_clear() && now.saturating_sub(since) < BUG_HINT_SHOW_NS;
                if still_valid {
                    self.place_bug_hint();
                } else {
                    self.dismiss_bug_hint();
                }
            }
        }
    }

    /// When the bug report callout next needs a frame, in the client's frame clock: at once if
    /// it should show and does not yet, because the frame that settles the table decides on
    /// the callout before the table settles, or when the one showing dismisses itself.
    pub(super) fn bug_hint_due(&self) -> Option<u64> {
        if self.bug_open() || self.console_open() {
            return None;
        }
        match self.features.bug_hint.phase {
            Phase::Idle => self.bug_hint_eligible().then_some(self.now),
            Phase::Showing { since } => Some(
                self.features.console().frame_time(
                    self.features
                        .bug()
                        .frame_time(since.saturating_add(BUG_HINT_SHOW_NS)),
                ),
            ),
            Phase::Done => None,
        }
    }

    /// Dismisses the callout and clears its float, if it is showing.
    pub(super) fn dismiss_bug_hint(&mut self) {
        if self.features.bug_hint.showing() {
            self.features.bug_hint.phase = Phase::Done;
            self.layer.float(floats::BUG_HINT, None);
            self.show_gear();
        }
    }

    fn mark_bug_hint_seen(&mut self) {
        if !self.settings.bug_hint_seen {
            self.settings.bug_hint_seen = true;
            self.requests
                .push_back(Request::SaveSettings(self.settings.clone()));
        }
    }

    /// Whether the current layout shows the top-right corner bug icon rather than keeping
    /// Report bug inside the compact menu.
    fn bug_hint_has_corner(&self) -> bool {
        let profile = self.show.table().profile();
        profile.data().hud.table.contains(&Piece::Gear) && profile.slot(SlotName::Gear).is_some()
    }

    /// Builds and mounts the one-time callout float.
    fn mount_bug_hint(&mut self) {
        let has_corner = self.bug_hint_has_corner();
        self.features.bug_hint.mounted_corner = has_corner;
        let words = if has_corner {
            self.words.format(&Msg::screen_bug_hint_corner())
        } else {
            self.words.format(&Msg::screen_bug_hint_gesture())
        };
        let mut callout = build_callout(&words, has_corner, self.data().flat.tooltip.fade_ms);
        callout.layer_depth = LayerDepth::Foreground;
        self.layer.float(floats::BUG_HINT, Some(callout));
        self.place_bug_hint();
    }

    /// Updates the callout float's anchor position for the current window and profile layout.
    fn place_bug_hint(&mut self) {
        let has_corner = self.bug_hint_has_corner();
        if has_corner != self.features.bug_hint.mounted_corner {
            self.mount_bug_hint();
            return;
        }
        let profile = self.show.table().profile();
        let look = if has_corner {
            let Some(slot) = profile.slot(SlotName::Gear) else {
                return;
            };
            // The corner column stacks Gear, CORNER_GAP, then Bug, each `size::ICON_BUTTON` tall.
            let bug_left = slot.rect.right() - size::ICON_BUTTON;
            let bug_mid_y =
                slot.rect.y + size::ICON_BUTTON + size::CORNER_GAP + size::ICON_BUTTON * 0.5;
            FloatLook {
                point: Vec2::new(bug_left - CALLOUT_GAP, bug_mid_y),
                anchor: Vec2::new(1.0, 0.5),
                ..FloatLook::default()
            }
        } else {
            let y = profile
                .slot(SlotName::Menu)
                .map_or(size::ICON_BUTTON + space::L, |slot| {
                    slot.rect.bottom() + space::S
                });
            FloatLook {
                point: Vec2::new(self.window.size.width * 0.5, y),
                anchor: Vec2::new(0.5, 0.0),
                ..FloatLook::default()
            }
        };
        self.layer.set_float_look(floats::BUG_HINT, look);
    }
}

/// Builds the purple accent callout element. When `has_corner` is true, a right-pointing caret
/// sits flush against the pill's right edge pointing at the bug icon; otherwise, a centered
/// wrapping pill describes the two-finger double-tap gesture.
fn build_callout(words: &str, has_corner: bool, fade_ms: f32) -> Element {
    let mut label = text(words)
        .style(type_style::TIP)
        .color(color::TEXT)
        .text_align(if has_corner {
            TextAlign::Start
        } else {
            TextAlign::Center
        });
    if !has_corner {
        label = label.wrap(true);
    }

    let mut pill = row()
        .background(color::PRIMARY)
        .border((color::PRIMARY_RIM, PILL_BORDER))
        .radius(PILL_RADIUS)
        .child(label);
    pill.style.background_image = vec![gradient::PRIMARY];
    pill.style.padding = [PILL_PAD_Y, PILL_PAD_X, PILL_PAD_Y, PILL_PAD_X];
    pill.style.box_shadow = shadow::PRIMARY.to_vec();
    if !has_corner {
        pill = pill.max_width(MOBILE_MAX_WIDTH);
    }

    let mut root = row()
        .name(BUG_HINT_NAME)
        .align_items(Align::Center)
        .background([0; 4])
        .border(([0; 4], 0.0))
        .on_press(Message::Dismiss)
        .enter(Presence::fade(Timing::new(
            fade_ms,
            0.0,
            kit_base::pose::Curve::EASE_OUT,
        )))
        .child(pill);

    if has_corner {
        let mut caret = Element::new(Role::Text)
            .width(f32::from(icons::CARET_SIDE))
            .height(f32::from(icons::CARET_SIDE))
            .color(color::PRIMARY_RIM);
        caret.shows = Some(Shown::Icon(icons::CARET_RIGHT, icons::CARET_SIDE));
        root = root.child(caret);
    }

    root
}

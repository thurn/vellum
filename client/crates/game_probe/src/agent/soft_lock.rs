//! Soft-lock detection shared between the autoplayer and the live client's runtime probe.

use kit_frame::frame::{Frame, Role, StateBits};
use kit_probe::agent::{press_point, pressable};
use kit_scene::hit::bounds;
use vellum_protocol::protocol::DecisionId;

use super::controls::{Control, Names};

/// How long the live client waits before showing the console hint, in nanoseconds.
const SOFT_LOCK_HINT_AFTER: u64 = 5_000_000_000;

/// The name of the notice the client shows over a failure (`app_screens::failure::NOTICE`, a
/// crate above this one), which answers no decision. `vellum_client`'s autoplay tests check
/// that the two agree.
pub const FAILURE_NOTICE: &str = "failure notice";

/// Whether a reachable element at `index` can answer an open decision.
#[must_use]
pub fn answers_element(names: &Names, frame: &Frame, index: u32) -> bool {
    let element = &frame.resolved[index as usize];
    let name = frame.name(element.name);
    if element.state.has(StateBits::DISABLED) || names.never_pressed(name) {
        return false;
    }
    match element.role {
        Role::Card => {
            element.state.0 & (StateBits::ELIGIBLE | StateBits::SELECTED | StateBits::TARGET) != 0
        }
        Role::Toggle => false,
        _ => {
            name != FAILURE_NOTICE
                && ![
                    Control::Settings,
                    Control::Menu,
                    Control::ReturnToGame,
                    Control::Phase,
                    Control::ShowLog,
                    Control::HideLog,
                    Control::Console,
                ]
                .iter()
                .any(|&control| names.is(control, name))
        }
    }
}

/// Whether `frame` contains at least one enabled, clickable element that can answer an open
/// human decision, or a pile that opens on a card that can.
#[must_use]
pub fn has_clickable_answer(names: &Names, frame: &Frame) -> bool {
    pressable(frame)
        .any(|index| answers_element(names, frame, index) && press_point(frame, index).is_some())
        || (0..frame.resolved.len() as u32).any(|index| {
            frame.resolved[index as usize].role == Role::Card
                && answers_element(names, frame, index)
                && opens_on(frame, index)
        })
}

/// Whether a press opens the pile that holds the covered card at `index`. The phone stacks a
/// player's permanents of one row, and a press on the front one shows them all, so a choice among
/// the cards behind it can be answered though none can be pressed yet.
fn opens_on(frame: &Frame, index: u32) -> bool {
    let card = &frame.resolved[index as usize];
    let centre = bounds(card).centre();
    pressable(frame).any(|front| {
        let element = &frame.resolved[front as usize];
        element.role == Role::Card
            && element.place == card.place
            && bounds(element).contains(centre)
            && press_point(frame, front).is_some()
    })
}

/// Tracks how long the live client has had an open human decision with nothing clickable to
/// answer it, firing once per stuck decision after [`SOFT_LOCK_HINT_AFTER`].
#[derive(Debug, Default)]
pub struct RuntimeProbe {
    since: Option<(DecisionId, u64)>,
    reported: Option<DecisionId>,
    names: Names,
}

impl RuntimeProbe {
    /// Checks the frame at `now` (in nanoseconds) and returns `true` the first time the open
    /// human decision has had nothing clickable for [`SOFT_LOCK_HINT_AFTER`].
    pub fn check(&mut self, now: u64, open: Option<DecisionId>, frame: &Frame) -> bool {
        let Some(decision) = open else {
            self.since = None;
            self.reported = None;
            return false;
        };
        if self.reported == Some(decision) {
            return false;
        }
        if has_clickable_answer(&self.names, frame) {
            self.since = None;
            return false;
        }
        match self.since {
            Some((id, start)) if id == decision => {
                if now.saturating_sub(start) >= SOFT_LOCK_HINT_AFTER {
                    self.reported = Some(decision);
                    self.since = None;
                    return true;
                }
            }
            _ => {
                self.since = Some((decision, now));
            }
        }
        false
    }

    /// When the current stuck decision will reach [`SOFT_LOCK_HINT_AFTER`], in nanoseconds.
    #[must_use]
    pub fn due(&self) -> Option<u64> {
        self.since
            .map(|(_, start)| start.saturating_add(SOFT_LOCK_HINT_AFTER))
    }

    /// Stop timing while a modal is open, scripts are playing, or a click awaits a reply.
    pub fn pause(&mut self) {
        self.since = None;
    }

    /// Clears all tracked state, such as when leaving a game.
    pub fn reset(&mut self) {
        self.since = None;
        self.reported = None;
    }
}

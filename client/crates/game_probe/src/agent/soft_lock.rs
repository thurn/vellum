//! Soft-lock detection shared between the autoplayer and the live client's runtime probe.

use kit_frame::frame::{Frame, Role, StateBits};
use kit_probe::agent::{press_point, pressable};
use vellum_protocol::protocol::DecisionId;

/// How long the live client waits before showing the console hint, in nanoseconds.
const SOFT_LOCK_HINT_AFTER: u64 = 5_000_000_000;

/// The buttons the autoplayer and soft-lock probe ignore: those that end or leave the game,
/// "Choose for me" (which hands the decision to the AI), and "Report bug".
pub const NEVER_PRESSED: [&str; 6] = [
    "Concede",
    "Choose for me",
    "Quit",
    "New Game",
    "Leave table",
    "Report bug",
];

/// Whether a reachable element at `index` can answer an open decision.
#[must_use]
pub fn answers_element(frame: &Frame, index: u32) -> bool {
    let element = &frame.resolved[index as usize];
    let name = frame.name(element.name);
    if element.state.has(StateBits::DISABLED) || NEVER_PRESSED.contains(&name) {
        return false;
    }
    match element.role {
        Role::Card => {
            element.state.0 & (StateBits::ELIGIBLE | StateBits::SELECTED | StateBits::TARGET) != 0
        }
        Role::Toggle => false,
        _ => !matches!(
            name,
            "Settings"
                | "Menu"
                | "Return to Game"
                | "Phase"
                | "Show log"
                | "Hide log"
                | "Console"
                | "failure notice"
        ),
    }
}

/// Whether `frame` contains at least one enabled, clickable element that can answer an open
/// human decision.
#[must_use]
pub fn has_clickable_answer(frame: &Frame) -> bool {
    pressable(frame)
        .any(|index| answers_element(frame, index) && press_point(frame, index).is_some())
}

/// Tracks how long the live client has had an open human decision with nothing clickable to
/// answer it, firing once per stuck decision after [`SOFT_LOCK_HINT_AFTER`].
#[derive(Debug, Default)]
pub struct RuntimeProbe {
    since: Option<(DecisionId, u64)>,
    reported: Option<DecisionId>,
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
        if has_clickable_answer(frame) {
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
        *self = Self::default();
    }
}

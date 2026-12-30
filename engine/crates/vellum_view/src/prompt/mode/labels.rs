//! The choice of a label, "left" or "right", for an attacker.

use vellum_messages::Msg;
use vellum_protocol::prompt::PlaceName;

use super::{Marked, Mode, Pile};
use crate::protocol::{CandidateView, ObjectId};
use crate::script::{Mark, Subject};

/// What the button of a pile says: "Choose" under a pile that has a label of its own, and the
/// label itself for the piles "left" and "right".
pub(super) fn pile_button<'a>(
    piles: &[Pile],
    choose: &'a Msg,
    candidate: &'a CandidateView,
) -> &'a Msg {
    match piles.first() {
        Some(pile) if pile.place == Some(PlaceName::LeftPile) => &candidate.label,
        _ => choose,
    }
}

impl Mode {
    /// This choice of a label for `attacker`, if it is one
    /// ([`vellum_engine::card::Prompt::labelled_attacker`]), which is marked as chosen.
    pub(in crate::prompt) fn labelling(self, attacker: Option<ObjectId>) -> Mode {
        let marked = attacker.map(|slot| Marked {
            on: Subject::Object { slot },
            mark: Mark::Selected,
        });
        Mode {
            counted: marked.or(self.counted),
            ..self
        }
    }
}

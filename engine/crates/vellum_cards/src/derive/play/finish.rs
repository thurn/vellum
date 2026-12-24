//! What a finished walk hands back as a run.

use vellum_card::CardDef;
use vellum_engine::{Outcome, StallReason};
use vellum_scenario::{Action, Assertion, Ending};

use super::{Run, Walk};
use crate::derive::position::Place;

impl Walk {
    /// The run, done: a script that ends the game says so, or the runner, which plays no
    /// further than its last action asks, would stop before the end. In a mana opening, keep
    /// the run when the card produced mana, even if its activation cost removed it.
    pub(in crate::derive) fn finish(self, def: &'static CardDef, place: Place) -> Run {
        let Walk { live, mut run, .. } = self;
        let s = live.state();
        // A game that outgrew the small layout stopped partway through an event. The product
        // replays it in the large layout, so what this run reached is no scenario.
        if s.outcome() == Some(Outcome::Stalled(StallReason::Capacity)) {
            run.unavailable = true;
        }
        let ending = match s.outcome() {
            Some(Outcome::Win(player)) => Some(Ending::Win { player }),
            Some(Outcome::Draw) => Some(Ending::Draw),
            _ => None,
        };
        let outcome = ending.map(|outcome| Action::assert(Assertion::Outcome { outcome }));
        run.actions.extend(outcome);
        if let Place::Mana(face, _) = place {
            run.touched = live.made_mana(def.face_name(face)) || live.made_mana(def.name);
        }
        run
    }
}

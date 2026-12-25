//! What a finished walk hands back as a run.

use vellum_card::{CardDef, Effect};
use vellum_engine::{Outcome, StallReason};
use vellum_scenario::{Action, Assertion, Ending};

use super::{Run, Walk};
use crate::derive::position::Place;

/// Whether some ability of `def` starts a subgame.
fn starts_subgame(def: &CardDef) -> bool {
    def.faces
        .iter()
        .flat_map(|face| face.abilities.iter().chain(face.grants))
        .any(|a| {
            a.data_effects()
                .any(|e| e.any(&|i| matches!(i, Effect::Subgame)))
        })
}

impl Walk {
    /// The run, done: a script that ends the game says so, or the runner, which plays no
    /// further than its last action asks, would stop before the end. In a mana opening, keep
    /// the run when the card produced mana, even if its activation cost removed it.
    pub(in crate::derive) fn finish(self, def: &'static CardDef, place: Place) -> Run {
        let Walk { live, mut run, .. } = self;
        let s = live.state();
        // A game that outgrew the small layout stopped partway through an event. The product
        // replays it in the large layout, so what this run reached is no scenario. A subgame
        // needs the large layout from its start, so its card's run always stops there: its
        // actions reach no further than the resolution that starts the subgame, and replay.
        if s.outcome() == Some(Outcome::Stalled(StallReason::Capacity)) && !starts_subgame(def) {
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

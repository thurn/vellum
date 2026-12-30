//! What a finished walk hands back as a run.

use std::cell::Cell;
use vellum_card::ManaGain;

use vellum_card::{Amount, CardDef, Effect};
use vellum_engine::{Layout, Outcome, REMEMBERED_MANA, StallReason};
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

/// Whether one ability of `def` adds more restricted mana than Small's pool holds. Such a game
/// starts in Large when replayed, so the generator keeps the run that stopped at capacity.
fn overfills_the_pool(def: &CardDef) -> bool {
    def.faces
        .iter()
        .flat_map(|face| face.abilities.iter().chain(face.grants))
        .any(|ability| {
            let added = Cell::new(0_usize);
            for effect in ability.data_effects() {
                effect.any(&|effect| {
                    if let Effect::Mana(
                        ManaGain::OfKind {
                            amount: Amount::Fixed(n),
                            spent_only: Some(_),
                            ..
                        }
                        | ManaGain::RestrictedCombination {
                            amount: Amount::Fixed(n),
                            ..
                        }
                        | ManaGain::KeptRestrictedCombination {
                            amount: Amount::Fixed(n),
                            ..
                        },
                    ) = effect
                    {
                        added.set(added.get() + usize::from(*n));
                    }
                    false
                });
            }
            added.get() > REMEMBERED_MANA
        })
}

impl<L: Layout> Walk<L> {
    /// The run, done: a script that ends the game says so, or the runner, which plays no
    /// further than its last action asks, would stop before the end. In a mana opening, keep
    /// the run when the card produced mana, even if its activation cost removed it.
    pub(in crate::derive) fn finish(self, def: &'static CardDef, place: Place) -> Run {
        let Walk { live, mut run, .. } = self;
        let s = live.state();
        // A game that outgrew the small layout stopped partway through an event. The product
        // replays it in the large layout, so what this run reached is no scenario. A card that
        // starts a subgame or adds more restricted mana than Small's pool holds always starts in
        // Large when replayed, so its actions reach the resolution and are kept.
        if s.outcome() == Some(Outcome::Stalled(StallReason::Capacity))
            && !starts_subgame(def)
            && !overfills_the_pool(def)
        {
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

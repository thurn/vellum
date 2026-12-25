// Generated from the card store by `just card header`: notes go below the end marker.
//! The Sixth Doctor {4}{G}{U}
//! Legendary Creature — Time Lord Doctor, 3/3
//!
//! Time Lord's Prerogative — Whenever you cast a historic spell, copy it, except the copy isn't
//! legendary. This ability triggers only once each turn. (Artifacts, legendaries, and Sagas are
//! historic. A copy of a permanent spell becomes a token.)
// End of the generated card header.
// Provisional (unread f0ea9a78fdd7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheSixthDoctor
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Historic))
            .triggers_once_each_turn()
            .effect(&copy_spell_except_keeping_targets(
                Objects::TriggeredOn,
                ExceptIx::new(0),
            )),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Time Lord's Prerogative")])
    .excepts(&[CopyException(&[CopyChange::WithoutSupertypes(
        Supertypes::LEGENDARY,
    )])])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Glorious Gale {1}{U}
//! Instant
//!
//! Counter target creature spell. If it was a legendary spell, the Ring tempts you.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GloriousGale
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&if_else(
            Condition::Is(target(), Filter::Supertypes(Supertypes::LEGENDARY)),
            &sequence(&[counter(target()), ring_tempts(you())]),
            &counter(target()),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);

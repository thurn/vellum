// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychic Barrier {U}{U}
//! Instant
//!
//! Counter target creature spell. Its controller loses 1 life.
// End of the generated card header.
// Provisional (unread a036dd0a32b7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PsychicBarrier
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            counter(target()),
            lose_life(controller_of(target()), 1),
        ]))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Countersquall {U}{B}
//! Instant
//!
//! Counter target noncreature spell. Its controller loses 2 life.
// End of the generated card header.
// Provisional (unread 7e01f58797ce, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Countersquall
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Not(&Filter::Types(Types::CREATURE)),
        ))
        .effect(&sequence(&[
            counter(target()),
            lose_life(controller_of(target()), 2),
        ]))])
    .card();

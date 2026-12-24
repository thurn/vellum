// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychic Strike {1}{U}{B}
//! Instant
//!
//! Counter target spell. Its controller mills two cards.
// End of the generated card header.
// Provisional (unread 0eadfb84dd47, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PsychicStrike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            mill(controller_of(target()), 2),
        ]))])
    .card();

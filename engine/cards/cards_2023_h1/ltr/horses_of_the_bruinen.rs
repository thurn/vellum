// Generated from the card store by `just card header`: notes go below the end marker.
//! Horses of the Bruinen {3}{U}{U}
//! Sorcery
//!
//! Return up to two target creatures to their owners' hands. Scry 1. The Ring tempts you.
// End of the generated card header.
// Provisional (unread 69c0887f63a5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HorsesOfTheBruinen
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            scry(you(), 1),
            ring_tempts(you()),
        ]))])
    .card()
    .creating(&[
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);

// Generated from the card store by `just card header`: notes go below the end marker.
//! Unwind {2}{U}
//! Instant
//!
//! Counter target noncreature spell. Untap up to three lands.
// End of the generated card header.
// Provisional (unread 62a6af87b548, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Unwind
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Not(&Filter::Types(Types::CREATURE)),
        ))
        .effect(&sequence(&[
            counter(target()),
            untap_up_to(you(), 3, permanents(Filter::Types(Types::LAND))),
        ]))])
    .card();

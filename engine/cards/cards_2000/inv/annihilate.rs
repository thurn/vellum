// Generated from the card store by `just card header`: notes go below the end marker.
//! Annihilate {3}{B}{B}
//! Instant
//!
//! Destroy target nonblack creature. It can't be regenerated.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 6759fcb07d65, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Annihilate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ]),
        ))
        .effect(&sequence(&[
            destroy_without_regeneration(target()),
            draw(you(), 1),
        ]))])
    .card();

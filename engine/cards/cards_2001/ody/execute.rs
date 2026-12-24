// Generated from the card store by `just card header`: notes go below the end marker.
//! Execute {2}{B}
//! Instant
//!
//! Destroy target white creature. It can't be regenerated.
//! Draw a card.
// End of the generated card header.
// Provisional (unread d9bc2ab918f7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Execute
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::WHITE),
            ]),
        ))
        .effect(&sequence(&[
            destroy_without_regeneration(target()),
            draw(you(), 1),
        ]))])
    .card();

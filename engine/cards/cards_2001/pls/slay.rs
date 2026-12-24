// Generated from the card store by `just card header`: notes go below the end marker.
//! Slay {2}{B}
//! Instant
//!
//! Destroy target green creature. It can't be regenerated.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 03d575394954, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Slay
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::GREEN),
            ]),
        ))
        .effect(&sequence(&[
            destroy_without_regeneration(target()),
            draw(you(), 1),
        ]))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Expunge {2}{B}
//! Instant
//!
//! Destroy target nonartifact, nonblack creature. It can't be regenerated.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread cc34511c37f8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Expunge
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Types(Types::ARTIFACT)),
                    Filter::Not(&Filter::Colors(Colors::BLACK)),
                ]),
            ))
            .effect(&destroy_without_regeneration(target())),
        Ability::cycling(mana("{2}")),
    ])
    .card();

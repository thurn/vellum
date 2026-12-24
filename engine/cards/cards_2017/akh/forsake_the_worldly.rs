// Generated from the card store by `just card header`: notes go below the end marker.
//! Forsake the Worldly {2}{W}
//! Instant
//!
//! Exile target artifact or enchantment.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread a474f855c3b1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForsakeTheWorldly
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            ))
            .effect(&exile(target())),
        Ability::cycling(mana("{2}")),
    ])
    .card();

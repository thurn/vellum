// Generated from the card store by `just card header`: notes go below the end marker.
//! Forsake the Worldly {2}{W}
//! Instant
//!
//! Exile target artifact or enchantment.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft a474f855c3b1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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

// Generated from the card store by `just card header`: notes go below the end marker.
//! Barrier Breach {2}{G}
//! Instant
//!
//! Exile up to three target enchantments.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 2ade75928246: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarrierBreach
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::up_to(
                3,
                TargetKind::Permanent,
                Filter::Types(Types::ENCHANTMENT),
            ))
            .effect(&exile(target())),
        Ability::cycling(mana("{2}")),
    ])
    .card();

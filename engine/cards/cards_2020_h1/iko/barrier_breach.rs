// Generated from the card store by `just card header`: notes go below the end marker.
//! Barrier Breach {2}{G}
//! Instant
//!
//! Exile up to three target enchantments.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 2ade75928246, rulings, ui): `just set debt` says what is left to settle.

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

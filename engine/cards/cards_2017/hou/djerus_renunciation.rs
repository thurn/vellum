// Generated from the card store by `just card header`: notes go below the end marker.
//! Djeru's Renunciation {1}{W}
//! Instant
//!
//! Tap up to two target creatures.
//! Cycling {W} ({W}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 1eba14e737f9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DjerusRenunciation
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&Effect::Tap(target())),
        Ability::cycling(mana("{W}")),
    ])
    .card();

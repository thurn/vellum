// Generated from the card store by `just card header`: notes go below the end marker.
//! Farsight Ritual {2}{U}{U}
//! Instant
//!
//! Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
//! Look at the top four cards of your library. If this spell was bargained, look at the top eight
//! cards of your library instead. Put two of them into your hand and the rest on the bottom of your
//! library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FarsightRitual
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Paid(CastingKind::Bargain),
        &dig(you(), 8, taken_into_hand(2), LibraryOrder::Random),
        &dig(you(), 4, taken_into_hand(2), LibraryOrder::Random),
    ))])
    .casting(&[CastingOption::Bargain])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Seething Song {2}{R}
//! Instant
//!
//! Add {R}{R}{R}{R}{R}.
// End of the generated card header.
// Provisional (unread 3fe51a0c68bd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeethingSong
    .abilities(&[Ability::spell().effect(&add_mana_of_kind(
        you(),
        ManaColor::Red,
        Amount::Fixed(5),
    ))])
    .card();

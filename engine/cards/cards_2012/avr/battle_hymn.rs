// Generated from the card store by `just card header`: notes go below the end marker.
//! Battle Hymn {1}{R}
//! Instant
//!
//! Add {R} for each creature you control.
// End of the generated card header.
// Provisional (unread 2b53d8d486cf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattleHymn
    .abilities(&[Ability::spell().effect(&add_mana_of_kind(
        you(),
        ManaColor::Red,
        Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
    ))])
    .card();

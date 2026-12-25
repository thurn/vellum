// Generated from the card store by `just card header`: notes go below the end marker.
//! Brightstone Ritual {R}
//! Instant
//!
//! Add {R} for each Goblin on the battlefield.
// End of the generated card header.
// Provisional (unread 3e55c8402f3c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrightstoneRitual
    .abilities(&[Ability::spell().effect(&add_mana_of_kind(
        you(),
        ManaColor::Red,
        Amount::Count(&permanents(Filter::Subtype(Subtype::Goblin))),
    ))])
    .card();

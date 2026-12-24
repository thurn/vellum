// Generated from the card store by `just card header`: notes go below the end marker.
//! Krark-Clan Stoker {2}{R}
//! Creature — Goblin Shaman, 2/2
//!
//! {T}, Sacrifice an artifact: Add {R}{R}.
// End of the generated card header.
// Provisional (unread cb62b0a501be, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrarkClanStoker
    .abilities(&[Ability::mana(
        Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
        ]),
        ManaSet::of(ManaColor::Red, 2),
    )])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Oakshade Stalker {2}{G}
//! Creature — Human Ranger Werewolf, 3/3
//!
//! You may cast this spell as though it had flash if you pay {2} more to cast it.
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Moonlit Ambusher
//! Creature — Werewolf, 6/3
//!
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::OakshadeStalker,
    PrintedShape::OakshadeStalker,
    &[
        Printed::OakshadeStalker
            .casting(&[CastingOption::AdditionalForFlash {
                cost: mana("{2}"),
                parts: &[],
            }])
            .abilities(&[Ability::daybound()]),
        Printed::MoonlitAmbusher.abilities(&[Ability::nightbound()]),
    ],
);

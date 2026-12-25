// Generated from the card store by `just card header`: notes go below the end marker.
//! Weaver of Blossoms {2}{G}
//! Creature — Human Werewolf, 2/3
//!
//! {T}: Add one mana of any color.
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Blossom-Clad Werewolf
//! Creature — Werewolf, 3/4
//!
//! {T}: Add two mana of any one color.
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Provisional (unread f68ff2a82bd9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::WeaverOfBlossoms,
    PrintedShape::WeaverOfBlossoms,
    &[
        Printed::WeaverOfBlossoms.abilities(&[
            Ability::tap_for_mana(ManaSet::any_color(1)),
            Ability::daybound(),
        ]),
        Printed::BlossomCladWerewolf.abilities(&[
            Ability::tap_for_mana(ManaSet::any_color(2)),
            Ability::nightbound(),
        ]),
    ],
);

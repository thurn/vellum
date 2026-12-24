// Generated from the card store by `just card header`: notes go below the end marker.
//! Beastcaller Savant {1}{G}
//! Creature — Elf Shaman Ally, 1/1
//!
//! Haste
//! {T}: Add one mana of any color. Spend this mana only to cast a creature spell.
// End of the generated card header.
// Provisional (unread a6c932cb7b5a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeastcallerSavant
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&ManaRestriction {
            cast: Filter::Types(Types::CREATURE),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
    ])
    .card();

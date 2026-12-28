// Generated from the card store by `just card header`: notes go below the end marker.
//! Fíli and Kíli, Joyous {2}{R}
//! Legendary Creature — Dwarf Bard, 3/3
//!
//! Haste
//! {T}: Add {R}{R}. Spend this mana only to cast Dwarf, Equipment, and Saga spells.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiliAndKiliJoyous
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::tap_for_mana(ManaSet::of(ManaColor::Red, 2)).spent_only(&ManaRestriction {
            cast: Filter::AnyOf(&[
                Filter::Subtype(Subtype::Dwarf),
                Filter::Subtype(Subtype::Equipment),
                Filter::Subtype(Subtype::Saga),
            ]),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
    ])
    .card();

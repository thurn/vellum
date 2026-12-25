// Generated from the card store by `just card header`: notes go below the end marker.
//! Priest of Titania {1}{G}
//! Creature — Elf Druid, 1/1
//!
//! {T}: Add {G} for each Elf on the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PriestOfTitania
    .abilities(&[Ability::mana_of(
        Cost::TAP,
        &[Term::counted(
            ManaColor::Green,
            Amount::Count(&permanents(Filter::Subtype(Subtype::Elf))),
        )],
    )])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Rofellos, Llanowar Emissary {G}{G}
//! Legendary Creature — Elf Druid, 2/1
//!
//! {T}: Add {G} for each Forest you control.
// End of the generated card header.
// Provisional (unread 1d197e546ae2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RofellosLlanowarEmissary
    .abilities(&[Ability::mana_of(
        Cost::TAP,
        &[Term::counted(
            ManaColor::Green,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Forest),
                Filter::Whose(&Players::You),
            ]))),
        )],
    )])
    .card();

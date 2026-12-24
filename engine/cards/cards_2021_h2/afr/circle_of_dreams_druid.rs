// Generated from the card store by `just card header`: notes go below the end marker.
//! Circle of Dreams Druid {G}{G}{G}
//! Creature — Elf Druid, 2/1
//!
//! {T}: Add {G} for each creature you control.
// End of the generated card header.
// Provisional (unread 928db4cf35de, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CircleOfDreamsDruid
    .abilities(&[Ability::mana_of(
        Cost::TAP,
        &[Term::counted(
            ManaColor::Green,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        )],
    )])
    .card();

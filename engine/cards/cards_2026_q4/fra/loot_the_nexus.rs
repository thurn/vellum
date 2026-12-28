// Generated from the card store by `just card header`: notes go below the end marker.
//! Loot, the Nexus {2}{G}
//! Legendary Creature — Beast Noble, 2/1
//!
//! {T}: Choose a color. Add one mana of that color for each different power among creatures you
//! control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LootTheNexus
    .abilities(&[Ability::mana_of(
        Cost::TAP,
        &[Term::counted_of_one_color(Amount::Distinct(
            Quality::Power,
            &permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
        ))],
    )])
    .wordings(&[Wording::of(0).chooses_the_color()])
    .card();

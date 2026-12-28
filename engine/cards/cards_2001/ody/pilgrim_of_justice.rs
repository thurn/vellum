// Generated from the card store by `just card header`: notes go below the end marker.
//! Pilgrim of Justice {2}{W}
//! Creature — Human Cleric, 1/3
//!
//! Protection from red
//! {W}, Sacrifice this creature: The next time a red source of your choice would deal damage this
//! turn, prevent that damage.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PilgrimOfJustice
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
        }),
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::SACRIFICE])).effect(
            &prevent_next_damage_by_chosen_source(&Filter::Colors(Colors::RED)),
        ),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Pilgrim of Virtue {2}{W}
//! Creature — Human Cleric, 1/3
//!
//! Protection from black
//! {W}, Sacrifice this creature: The next time a black source of your choice would deal damage this
//! turn, prevent that damage.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PilgrimOfVirtue
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLACK,
            ))],
        }),
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::SACRIFICE])).effect(
            &prevent_next_damage_by_chosen_source(&Filter::Colors(Colors::BLACK)),
        ),
    ])
    .card();

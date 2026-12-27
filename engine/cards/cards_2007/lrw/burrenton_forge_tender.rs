// Generated from the card store by `just card header`: notes go below the end marker.
//! Burrenton Forge-Tender {W}
//! Creature — Kithkin Wizard, 1/1
//!
//! Protection from red
//! Sacrifice this creature: Prevent all damage a red source of your choice would deal this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurrentonForgeTender
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&prevent_damage(
            Recipients::Both(Players::EachPlayer, permanents(Filter::Any)),
            Prevention::All,
            Some(&Filter::Colors(Colors::RED)),
            PreventSide::To,
            false,
        )),
    ])
    .card();

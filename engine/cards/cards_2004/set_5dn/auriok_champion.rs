// Generated from the card store by `just card header`: notes go below the end marker.
//! Auriok Champion {W}{W}
//! Creature — Human Cleric, 1/1
//!
//! Protection from black and from red
//! Whenever another creature enters, you may gain 1 life.
// End of the generated card header.
// Phase draft 91d09e8c3a0c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuriokChampion
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLACK.union(Colors::RED),
            ))],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Enters,
                    vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&may(you(), &gain_life(you(), 1))),
    ])
    .card();

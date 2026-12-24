// Generated from the card store by `just card header`: notes go below the end marker.
//! Dross Harvester {1}{B}{B}
//! Creature — Horror, 4/4
//!
//! Protection from white
//! At the beginning of your end step, you lose 4 life.
//! Whenever a creature dies, you gain 2 life.
// End of the generated card header.
// Provisional (unread 7cf029c99c10, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrossHarvester
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::WHITE,
            ))],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .effect(&lose_life(you(), 4)),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&gain_life(you(), 2)),
    ])
    .card();

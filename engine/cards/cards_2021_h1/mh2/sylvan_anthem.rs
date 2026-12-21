// Generated from the card store by `just card header`: notes go below the end marker.
//! Sylvan Anthem {G}{G}
//! Enchantment
//!
//! Green creatures you control get +1/+1.
//! Whenever a green creature you control enters, scry 1.
// End of the generated card header.
// Phase draft 1605cdc0f340: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Colors(Colors::GREEN),
    ])),
);

pub static CARD: CardDef = Printed::SylvanAnthem
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::GREEN),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&scry(you(), 1)),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Judith, the Scourge Diva {1}{B}{R}
//! Legendary Creature — Human Shaman, 2/2
//!
//! Other creatures you control get +1/+0.
//! Whenever a nontoken creature you control dies, Judith deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread c122149f007d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::JudithTheScourgeDiva
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
    ])
    .card();

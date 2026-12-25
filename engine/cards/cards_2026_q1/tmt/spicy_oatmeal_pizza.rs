// Generated from the card store by `just card header`: notes go below the end marker.
//! Spicy Oatmeal Pizza {2}{R}
//! Artifact — Food
//!
//! When this artifact enters, it deals 4 damage to any target and 3 damage to you.
//! {2}, {T}, Sacrifice this artifact: You gain 3 life.
// End of the generated card header.
// Provisional (unread f9d66daebb17, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpicyOatmealPizza
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                deal_damage_to_any_target(4),
                deal_damage_to(you(), 3),
            ])),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 3)),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(1, Reference::It)])])
    .card();

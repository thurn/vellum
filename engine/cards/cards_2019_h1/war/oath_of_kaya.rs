// Generated from the card store by `just card header`: notes go below the end marker.
//! Oath of Kaya {1}{W}{B}
//! Legendary Enchantment
//!
//! When Oath of Kaya enters, it deals 3 damage to any target and you gain 3 life.
//! Whenever an opponent attacks a planeswalker you control with one or more creatures, Oath of Kaya
//! deals 2 damage to that player and you gain 2 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OathOfKaya
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                deal_damage_to_any_target(3),
                gain_life(you(), 3),
            ])),
        Ability::triggered(&Trigger::attacks_each_of_your_planeswalkers(
            Players::EachOpponent,
        ))
        .effect(&sequence(&[
            deal_damage_to(Players::ThatPlayer, 2),
            gain_life(you(), 2),
        ])),
    ])
    .wordings(&[
        Wording::of(0)
            .joined(&[Join::And])
            .refers(&[(1, Reference::It)]),
        Wording::of(1).joined(&[Join::And]),
    ])
    .card();

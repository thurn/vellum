// Generated from the card store by `just card header`: notes go below the end marker.
//! Bushi Tenderfoot {W}
//! Creature — Human Soldier, 1/1
//!
//! When a creature dealt damage by this creature this turn dies, flip this creature.
//!
//! Kenzo the Hardhearted
//! Legendary Creature — Human Samurai, 3/4
//!
//! Double strike; bushido 2 (Whenever this creature blocks or becomes blocked, it gets +2/+2 until
//! end of turn.)
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::DealtDamageByThisThisTurn,
    ])),
);

pub static CARD: CardDef = card_with_shape(
    Card::BushiTenderfoot,
    PrintedShape::BushiTenderfoot,
    &[
        Printed::BushiTenderfoot.abilities(&[Ability::triggered(&DIES).effect(&flip(this()))]),
        Printed::KenzoTheHardhearted
            .keywords(Keywords::DOUBLE_STRIKE)
            .abilities(&[Ability::bushido(2)]),
    ],
);

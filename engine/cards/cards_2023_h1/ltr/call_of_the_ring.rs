// Generated from the card store by `just card header`: notes go below the end marker.
//! Call of the Ring {1}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, the Ring tempts you.
//! Whenever you choose a creature as your Ring-bearer, you may pay 2 life. If you do, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CallOfTheRing
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&ring_tempts(you())),
        Ability::triggered(&const { Trigger::chooses_ring_bearer(Players::You) }).effect(
            &sequence(&[
                may_pay_cost(you(), Cost::of(ManaCost::NONE, &[CostPart::Life(2)])),
                if_then(if_you_do(), &draw(you(), 1)),
            ]),
        ),
    ])
    .card()
    .creating(&[
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);

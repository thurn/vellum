// Generated from the card store by `just card header`: notes go below the end marker.
//! Niv-Mizzet, Ghost Counsel {2}{W}{W}{B}{B}
//! Legendary Creature — Spirit Dragon, 4/4
//!
//! Flying
//! Whenever you gain life, you may pay that much life. If you do, draw that many cards.
//! {T}: Each opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NivMizzetGhostCounsel
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of_parts(&[CostPart::LifeFor(&Amount::Carried)]),
            ),
            if_then(
                if_you_do(),
                &Effect::Draw {
                    player: Players::You,
                    count: Amount::Carried,
                },
            ),
        ])),
        Ability::activated(Cost::TAP).effect(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();

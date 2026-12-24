// Generated from the card store by `just card header`: notes go below the end marker.
//! Curious Forager {2}{G}
//! Creature — Squirrel Druid, 3/2
//!
//! When this creature enters, you may forage. When you do, return target permanent card from your
//! graveyard to your hand. (To forage, exile three cards from your graveyard or sacrifice a Food.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CuriousForager
    .abilities(&[
        when_enters(&sequence(&[
            may_pay_cost(you(), Cost::part(&CostPart::FORAGE)),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::PERMANENT),
                yours(),
            ])))
            .effect(&return_to_hand(target())),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Murk Strider {3}{U}
//! Creature — Eldrazi Processor, 3/2
//!
//! Devoid (This card has no color.)
//! When this creature enters, you may put a card an opponent owns from exile into that player's
//! graveyard. If you do, return target creature to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MurkStrider
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            may_pay_cost(you(), Cost::of_parts(&[CostPart::process(1)])),
            if_then(if_you_do(), &return_to_hand(target())),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

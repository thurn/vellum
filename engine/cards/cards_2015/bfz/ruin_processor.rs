// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruin Processor {7}
//! Creature — Eldrazi Processor, 7/8
//!
//! When you cast this spell, you may put a card an opponent owns from exile into that player's
//! graveyard. If you do, you gain 5 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuinProcessor
    .abilities(&[Ability::triggered(&Trigger::CAST)
        .on_the_stack()
        .effect(&sequence(&[
            may_pay_cost(you(), Cost::of_parts(&[CostPart::process(1)])),
            if_then(if_you_do(), &gain_life(you(), 5)),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

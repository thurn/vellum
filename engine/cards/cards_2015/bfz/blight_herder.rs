// Generated from the card store by `just card header`: notes go below the end marker.
//! Blight Herder {5}
//! Creature — Eldrazi Processor, 4/5
//!
//! When you cast this spell, you may put two cards your opponents own from exile into their owners'
//! graveyards. If you do, create three 1/1 colorless Eldrazi Scion creature tokens. They have
//! "Sacrifice this token: Add {C}."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SCION;

pub static CARD: CardDef = Printed::BlightHerder
    .abilities(&[Ability::triggered(&Trigger::CAST)
        .on_the_stack()
        .effect(&sequence(&[
            may_pay_cost(you(), Cost::of_parts(&[CostPart::process(2)])),
            if_then(if_you_do(), &create_tokens(you(), &ELDRAZI_SCION, 3)),
        ]))])
    .card()
    .creating(&[&ELDRAZI_SCION]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

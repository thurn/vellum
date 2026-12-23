// Generated from the card store by `just card header`: notes go below the end marker.
//! Carrot Cake {1}{W}
//! Artifact — Food
//!
//! When this artifact enters and when you sacrifice it, create a 1/1 white Rabbit creature token
//! and scry 1. (Look at the top card of your library. You may put that card on the bottom.)
//! {2}, {T}, Sacrifice this artifact: You gain 3 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static RABBIT: CardDef = Token::RabbitToken.card();
const SACRIFICED: Trigger = Trigger::sacrifices(Players::You, Subject::This);

pub static CARD: CardDef = Printed::CarrotCake
    .abilities(&[
        Ability::triggered(&const { Trigger::ENTERS.also(&SACRIFICED) }).effect(&sequence(&[
            create_tokens(you(), &RABBIT, 1),
            scry(you(), 1),
        ])),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 3)),
    ])
    .card()
    .creating(&[&RABBIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

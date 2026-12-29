// Generated from the card store by `just card header`: notes go below the end marker.
//! Stone Idol Generator {5}
//! Artifact
//!
//! Whenever a creature you control attacks, you get {E} (an energy counter).
//! {T}, Pay six {E}: Create a 6/12 colorless Construct artifact creature token with trample.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Stone Idol Generator
static CONSTRUCT: CardDef = Token::ConstructTokenC612.keywords(Keywords::TRAMPLE).card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::StoneIdolGenerator
    .abilities(&[
        Ability::triggered(&TRIGGER_1).effect(&add_player_counters(you(), CounterKind::Energy, 1)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::PayCounters(CounterKind::Energy, 6),
        ]))
        .as_a_sorcery()
        .effect(&create_tokens(you(), &CONSTRUCT, 1)),
    ])
    .card()
    .creating(&[&CONSTRUCT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

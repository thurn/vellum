// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychic Possession {2}{U}{U}
//! Enchantment — Aura
//!
//! Enchant opponent
//! Skip your draw step.
//! Whenever enchanted opponent draws a card, you may draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PsychicPossession
    .abilities(&[
        Ability::spell().target(&TargetSpec::opponent()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TakeStep(TurnStep::Draw),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::draws(Players::Enchanted))
            .effect(&may(you(), &draw(you(), 1))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

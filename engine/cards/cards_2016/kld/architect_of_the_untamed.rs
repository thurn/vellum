// Generated from the card store by `just card header`: notes go below the end marker.
//! Architect of the Untamed {2}{G}
//! Creature — Elf Artificer Druid, 2/3
//!
//! Landfall — Whenever a land you control enters, you get {E} (an energy counter).
//! Pay eight {E}: Create a 6/6 colorless Beast artifact creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Architect of the Untamed
static BEAST: CardDef = Token::BeastToken.card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ArchitectOfTheUntamed
    .abilities(&[
        Ability::triggered(&TRIGGER_1)
            .landfall()
            .effect(&add_player_counters(you(), CounterKind::Energy, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::PayCounters(
            CounterKind::Energy,
            8,
        )]))
        .effect(&create_tokens(you(), &BEAST, 1)),
    ])
    .card()
    .creating(&[&BEAST]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

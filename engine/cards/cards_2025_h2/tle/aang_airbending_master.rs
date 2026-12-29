// Generated from the card store by `just card header`: notes go below the end marker.
//! Aang, Airbending Master {4}{W}
//! Legendary Creature — Human Avatar Ally, 4/4
//!
//! When Aang enters, airbend another target creature. (Exile it. While it's exiled, its owner may
//! cast it for {2} rather than its mana cost.)
//! Whenever one or more creatures you control leave the battlefield without dying, you get an
//! experience counter.
//! At the beginning of your upkeep, create a 1/1 white Ally creature token for each experience
//! counter you have.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;
// Token printings as made by: Aang, Airbending Master
static ALLY: CardDef = Token::AllyToken.card();

pub static CARD: CardDef = Printed::AangAirbendingMaster
    .abilities(&[
        when_enters(&airbend(target())).target(&TargetSpec::permanent(creature()).other()),
        Ability::triggered(
            &Trigger::of(TriggerEvent::LeavesWithoutDying, Subject::A(creature()))
                .whose(Players::You)
                .batched(),
        )
        .effect(&add_player_counters(you(), CounterKind::Experience, 1)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
            &create_tokens_arriving(
                you(),
                &ALLY,
                Amount::PlayerCounters(Players::You, CounterKind::Experience),
                Arrival::NONE,
            ),
        ),
    ])
    .card()
    .creating(&[&ALLY]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

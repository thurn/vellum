// Generated from the card store by `just card header`: notes go below the end marker.
//! Urabrask's Forge {2}{R}
//! Artifact
//!
//! At the beginning of combat on your turn, put an oil counter on this artifact, then create an X/1
//! red Phyrexian Horror creature token with trample and haste, where X is the number of oil
//! counters on this artifact. Sacrifice that token at the beginning of the next end step.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HORROR: CardDef = Token::PhyrexianHorrorTokenR
    .keywords(Keywords::TRAMPLE.union(Keywords::HASTE))
    .abilities(&[Ability::power_sized_by_x()])
    .card();

pub static CARD: CardDef = Printed::UrabrasksForge
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                add_counters(this(), CounterKind::Oil, 1),
                Effect::CreateSizedTokens(&SizedTokens {
                    player: Players::You,
                    token: &HORROR,
                    count: Amount::Fixed(1),
                    size: Amount::Counters(Objects::This, CounterKind::Oil),
                }),
                delay_with(1, those()),
            ]),
        ),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card()
    .creating(&[&HORROR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

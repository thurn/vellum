// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadow Urchin {2}{B/R}
//! Creature — Ouphe, 3/4
//!
//! Whenever this creature attacks, blight 1. (Put a -1/-1 counter on a creature you control.)
//! Whenever a creature you control with one or more counters on it dies, exile that many cards from
//! the top of your library. Until your next end step, you may play those cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "Whenever a creature you control with one or more counters on it dies".
const COUNTERED_CREATURE_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::A(Filter::All(&[creature(), yours(), with_any_counter()])),
);

pub static CARD: CardDef = Printed::ShadowUrchin
    .abilities(&[
        whenever_attacks(&Effect::Keyword(&KeywordEffect::Blight {
            player: Players::You,
            count: Amount::Fixed(1),
        })),
        Ability::triggered(&COUNTERED_CREATURE_DIES).effect(&sequence(&[
            exile(top_of_library_amount(
                &Players::You,
                &Amount::AllCounters(&Objects::TriggeredOn),
            )),
            permit_cast(
                you(),
                those(),
                Duration::UntilYourNextEndStep,
                CastTerms::PLAIN.played(),
            ),
        ])),
    ])
    .card();

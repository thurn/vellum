// Generated from the card store by `just card header`: notes go below the end marker.
//! Brainstealer Dragon {5}{B}{B}
//! Creature — Dragon Horror, 6/6
//!
//! Flying
//! At the beginning of your end step, exile the top card of each opponent's library. You may play
//! those cards for as long as they remain exiled. If you cast a spell this way, you may spend mana
//! as though it were mana of any color to cast it.
//! Whenever a nonland permanent an opponent owns enters the battlefield under your control, they
//! lose life equal to its mana value.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIRS_UNDER_YOU: Filter =
    Filter::All(&[nonland(), yours(), Filter::Not(&Filter::OwnedByController)]);

pub static CARD: CardDef = Printed::BrainstealerDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            exile(top_of_library(&Players::EachOpponent, 1)),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.played().any_color(),
            ),
        ])),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::A(THEIRS_UNDER_YOU),
        ))
        .effect(&Effect::LoseLife {
            player: Players::OwnerOf(Objects::TriggeredOn),
            amount: Amount::ManaValue(Objects::TriggeredOn),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DRAGON: &str = Card::BrainstealerDragon;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Each opponent's top card is exiled, and its owner loses life when you cast it",
    )
    .seats(3)
    .battlefield(P0, &[DRAGON, Card::Island, Card::Island])
    .library(P0, &[Card::Island, Card::Island])
    .library(P1, &[BEARS, Card::Island, Card::Island])
    .library(P2, &[Card::Forest, Card::Island, Card::Island])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.done_attacking(),
        advance_to(1, TurnStep::End),
        Resolve,
        Player(P1).has(Zone::Exile, BEARS, 1),
        Player(P2).has(Zone::Exile, Card::Forest, 1),
        advance_to(4, TurnStep::PrecombatMain),
        ME.casts(BEARS),
        Resolve,
        Resolve,
        ME.controls(BEARS, 1),
        Player(P1).life(18),
        Player(P2).life(20),
    ])];
}

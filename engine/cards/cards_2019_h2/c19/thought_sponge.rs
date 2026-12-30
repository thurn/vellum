// Generated from the card store by `just card header`: notes go below the end marker.
//! Thought Sponge {3}{U}
//! Creature — Sponge, 1/1
//!
//! Flash
//! This creature enters with a number of +1/+1 counters on it equal to the greatest number of cards
//! an opponent has drawn this turn.
//! When this creature dies, draw cards equal to its power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThoughtSponge
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Most(
                Players::EachOpponent,
                &Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
            ),
        )),
        Ability::triggered(&Trigger::DIES).effect(&Effect::Draw {
            player: you(),
            count: Amount::Power(Objects::This),
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPONGE: &str = Card::ThoughtSponge;
    const BELL: &str = Card::TempleBell;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("two opponents who each drew a card give the Sponge one counter")
                .seats(3)
                .interaction(&[BELL])
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[BELL, Card::Island, Card::Island, Card::Island, Card::Island],
                )
                .hand(P0, &[SPONGE])
                .library(P0, &[Card::Island; 3])
                .library(P1, &[Card::Island; 3])
                .library(P2, &[Card::Island; 3])
                .actions(&[
                    ME.activates(BELL, 0),
                    Resolve,
                    ME.casts(SPONGE),
                    Resolve,
                    ME.counters(SPONGE, CounterKind::PlusOne, 1),
                ]),
        ];
}

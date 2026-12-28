// Generated from the card store by `just card header`: notes go below the end marker.
//! Enlightened Confidant {1}{W}
//! Creature — Kor Cleric, 2/1
//!
//! Lifelink
//! At the beginning of your end step, if you gained life this turn, surveil 1. If you put a card
//! with mana value less than or equal to the amount of life you gained this turn into your
//! graveyard this way, put that card into your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GAINED: Amount = Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn);
// The cards this surveil put into the graveyard: its outcome.
static PUT: Objects = Objects::Those;

pub static CARD: CardDef = Printed::EnlightenedConfidant
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::GainedLifeThisTurn(Players::You))
            .effect(&sequence(&[
                surveil(you(), 1),
                return_to_hand(Objects::Matching(
                    &PUT,
                    Filter::stat(
                        Stat::ManaValue,
                        Comparison::AtMost,
                        StatValue::Amount(&GAINED),
                    ),
                )),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CONFIDANT: &str = Card::EnlightenedConfidant;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Enlightened Confidant puts a cheap surveilled card into your hand")
                .battlefield(P0, &[CONFIDANT])
                .library(P0, &[Card::Island])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(CONFIDANT),
                    ME.picks_up_to(Card::Island),
                    ME.has(Zone::Hand, Card::Island, 1),
                    ME.has(Zone::Graveyard, Card::Island, 0),
                ]),
        ];
}

// Generated from the card store by `just card header`: notes go below the end marker.
//! Fateful Tempest {2}{R}
//! Sorcery
//!
//! Council's dilemma — Starting with you, each player votes for past or present. You mill a card
//! for each past vote, then Fateful Tempest deals damage to each opponent equal to the total mana
//! value of cards milled this way. Exile the top card of your library for each present vote. Until
//! the end of your next turn, you may play the exiled cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PAST: Amount = Amount::Votes(0);
const PRESENT: Amount = Amount::Votes(1);

pub static CARD: CardDef = Printed::FatefulTempest
    .abilities(&[Ability::spell().effect(&Effect::vote(
        &["past", "present"],
        &sequence(&[
            Effect::Mill {
                player: you(),
                count: PAST,
            },
            Effect::DealDamage {
                to: Recipients::Players(Players::EachOpponent),
                amount: Amount::ManaValue(those()),
            },
            exile(top_of_library_amount(&you(), &PRESENT)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ]),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TEMPEST: &str = Card::FatefulTempest;
    const LANDS: &[&str] = &[Card::Mountain; 3];
    /// The place of each word among those the card lists.
    const PAST: u8 = 0;
    const PRESENT: u8 = 1;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A split vote mills a card for damage and exiles the next to play")
            .battlefield(P0, LANDS)
            .hand(P0, &[TEMPEST])
            .library(P0, &[Prop::Vanilla, Card::Mountain, Card::Island])
            .actions(&[
                ME.casts(TEMPEST),
                Resolve,
                ME.chooses_number(PAST),
                THEM.chooses_number(PRESENT),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.has(Zone::Exile, Card::Mountain, 1),
                THEM.life(18),
                ME.life(20),
                ME.plays(Card::Mountain),
                ME.controls(Card::Mountain, 4),
            ]),
        Scenario::new("Two present votes deal no damage and one land waits for the next turn")
            .battlefield(P0, LANDS)
            .hand(P0, &[TEMPEST])
            .library(
                P0,
                &[Card::Mountain, Card::Forest, Card::Island, Card::Island],
            )
            .library(P1, &[Card::Island; 2])
            .actions(&[
                ME.casts(TEMPEST),
                Resolve,
                ME.chooses_number(PRESENT),
                THEM.chooses_number(PRESENT),
                THEM.life(20),
                ME.has(Zone::Exile, Card::Mountain, 1),
                ME.has(Zone::Exile, Card::Forest, 1),
                ME.plays(Card::Mountain),
                advance_to(3, TurnStep::PrecombatMain),
                ME.plays(Card::Forest),
                ME.controls(Card::Forest, 1),
            ]),
        Scenario::new("Two past votes mill the only card of a library")
            .battlefield(P0, LANDS)
            .hand(P0, &[TEMPEST])
            .library(P0, &[Prop::Vanilla])
            .actions(&[
                ME.casts(TEMPEST),
                Resolve,
                ME.chooses_number(PAST),
                THEM.chooses_number(PAST),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.life(18),
                ME.has_cards(Zone::Exile, 0),
            ]),
    ];
}

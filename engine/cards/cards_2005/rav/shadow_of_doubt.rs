// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadow of Doubt {U/B}{U/B}
//! Instant
//!
//! ({U/B} can be paid with either {U} or {B}.)
//! Players can't search libraries this turn.
//! Draw a card.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShadowOfDoubt
    .abilities(&[Ability::spell().effect(&sequence(&[
        change_rule(
            &RuleChange {
                players: Players::EachPlayer,
                what: Governed::SearchLibraries,
                when: When::Never,
            },
            Duration::EndOfTurn,
        ),
        draw(you(), 1),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHADOW: &str = Card::ShadowOfDoubt;
    const TUTOR: &str = Card::DemonicTutor;
    const ARBITER: &str = Card::LeoninArbiter;

    pub const SCENARIOS: &[Scenario] = &[
        // The player whose spell it is may search again the next turn.
        Scenario::new("Shadow of Doubt cast in response keeps a tutor from finding a card")
            .interaction(&[TUTOR])
            .battlefield(P0, &[Card::Swamp, Card::Swamp])
            .hand(P0, &[TUTOR])
            .library(P0, &[Card::Plains, Card::Island])
            .battlefield(P1, &[Card::Island, Card::Island])
            .hand(P1, &[SHADOW])
            .library(P1, &[Card::Forest, Card::Forest])
            .actions(&[
                ME.casts(TUTOR),
                THEM.casts(SHADOW),
                // Neither player can respond, so it resolves unasked.
                THEM.has(Zone::Hand, Card::Forest, 1),
                Resolve,
                ME.has(Zone::Graveyard, TUTOR, 1),
                ME.has_cards(Zone::Hand, 0),
                ME.has_cards(Zone::Library, 2),
            ]),
        Scenario::new("Shadow of Doubt stops its own controller, and nobody once the turn ends")
            .interaction(&[TUTOR])
            .battlefield(P0, &[Card::Island, Card::Island, Card::Swamp, Card::Swamp])
            .hand(P0, &[SHADOW, TUTOR])
            .library(P0, &[Card::Plains, Card::Plains, Card::Plains])
            .battlefield(P1, &[Card::Swamp, Card::Swamp])
            .hand(P1, &[TUTOR])
            .library(P1, &[Card::Forest, Card::Forest, Card::Mountain])
            .actions(&[
                ME.casts(SHADOW),
                Resolve,
                ME.casts(TUTOR),
                Resolve,
                ME.has(Zone::Graveyard, TUTOR, 1),
                ME.has(Zone::Hand, Card::Plains, 1),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(TUTOR),
                Resolve,
                THEM.picks(Card::Mountain),
                THEM.has(Zone::Hand, Card::Mountain, 1),
            ]),
        // Paying {2} ignores only the effect of the Arbiter.
        Scenario::new("a player who pays for Leonin Arbiter still can't search")
            .interaction(&[TUTOR, ARBITER])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P0, &[TUTOR])
            .library(P0, &[Card::Plains, Card::Island])
            .battlefield(P1, &[ARBITER, Card::Island, Card::Island])
            .hand(P1, &[SHADOW])
            .library(P1, &[Card::Forest, Card::Forest])
            .actions(&[
                ME.activates(ARBITER, 1),
                ME.casts(TUTOR),
                THEM.casts(SHADOW),
                Resolve,
                ME.has(Zone::Graveyard, TUTOR, 1),
                ME.has_cards(Zone::Hand, 0),
            ]),
    ];
}

// Generated from the card store by `just card header`: notes go below the end marker.
//! Conundrum Sphinx {2}{U}{U}
//! Creature — Sphinx, 4/4
//!
//! Flying
//! Whenever this creature attacks, each player chooses a card name. Then each player reveals the
//! top card of their library. If the card a player revealed has the name they chose, that player
//! puts it into their hand. If it doesn't, that player puts it on the bottom of their library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConundrumSphinx
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
        choose_value(Players::EachPlayer, ChosenKind::CardName),
        reveal(top_of_library(&Players::EachPlayer, 1)),
        return_to_hand(Objects::RevealedAsNamed),
        put_into_library(
            Objects::RevealedBy(&Players::EachPlayer),
            LibraryPosition::Bottom,
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPHINX: &str = Card::ConundrumSphinx;

    pub const SCENARIOS: &[Scenario] = &[
        // The opponent reveals the card the Sphinx's controller named, not the one they named.
        Scenario::new("Conundrum Sphinx gives a card only to the player who named it")
            .battlefield(P0, &[SPHINX])
            .library(P0, &[Card::Forest, Card::Plains, Card::Swamp])
            .library(P1, &[Card::Forest, Card::Island, Card::Swamp])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SPHINX),
                Resolve,
                ME.names(Card::Forest),
                THEM.names(Card::Island),
                ME.has(Zone::Hand, Card::Forest, 1),
                ME.library_top(&[Card::Plains, Card::Swamp]),
                THEM.has_cards(Zone::Hand, 0),
                THEM.library_top(&[Card::Island, Card::Swamp, Card::Forest]),
            ]),
        // The Mountain leaves a decision in this turn, before the opponent's next draw.
        Scenario::new("Conundrum Sphinx gives an opponent the card they named")
            .battlefield(P0, &[SPHINX])
            .hand(P0, &[Card::Mountain])
            .library(P0, &[Card::Forest, Card::Plains, Card::Swamp])
            .library(P1, &[Card::Island, Card::Forest, Card::Swamp])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SPHINX),
                Resolve,
                ME.names(Card::Island),
                THEM.names(Card::Island),
                ME.has_cards(Zone::Hand, 1),
                ME.library_top(&[Card::Plains, Card::Swamp, Card::Forest]),
                THEM.has(Zone::Hand, Card::Island, 1),
                THEM.library_top(&[Card::Forest, Card::Swamp]),
            ]),
    ];
}

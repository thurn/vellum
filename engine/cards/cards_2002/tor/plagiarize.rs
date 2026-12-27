// Generated from the card store by `just card header`: notes go below the end marker.
//! Plagiarize {3}{U}
//! Instant
//!
//! Until end of turn, if target player would draw a card, instead that player skips that draw and
//! you draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Plagiarize
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&replace_draws_until(
            target_player(),
            &draw(you(), 1),
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PLAGIARIZE: &str = Card::Plagiarize;
    const RECALL: &str = Card::AncestralRecall;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] = &[
        // The draw step's draw and three more go to the caster, and the next turn's do not.
        Scenario::new("Plagiarize takes every card an opponent would draw this turn")
            .interaction(&[RECALL])
            .at(2, P1, TurnStep::Upkeep)
            .battlefield(P0, &[ISLAND; 4])
            .hand(P0, &[PLAGIARIZE])
            .library(P0, &[Card::Plains; 8])
            .battlefield(P1, &[ISLAND])
            .hand(P1, &[RECALL])
            .library(P1, &[Card::Swamp; 8])
            .actions(&[
                THEM.passes(),
                ME.casts(PLAGIARIZE),
                ME.targets_player(THEM),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                ME.has(Zone::Hand, Card::Plains, 1),
                THEM.casts(RECALL),
                THEM.targets_player(THEM),
                Resolve,
                ME.has(Zone::Hand, Card::Plains, 4),
                THEM.has(Zone::Hand, Card::Swamp, 0),
                THEM.has_cards(Zone::Library, 8),
                advance_to(4, TurnStep::PrecombatMain),
                THEM.has(Zone::Hand, Card::Swamp, 1),
            ]),
        // A ruling: "It will not cause an infinite loop since a replacement effect can't modify
        // the same event more than once."
        Scenario::new("Plagiarize aimed at its caster changes nothing")
            .interaction(&[RECALL])
            .battlefield(P0, &[ISLAND; 5])
            .hand(P0, &[PLAGIARIZE, RECALL])
            .library(P0, &[Card::Plains; 6])
            .actions(&[
                ME.casts(PLAGIARIZE),
                ME.targets_player(ME),
                Resolve,
                ME.casts(RECALL),
                ME.targets_player(ME),
                Resolve,
                ME.has(Zone::Hand, Card::Plains, 3),
            ]),
        // A ruling: "If you target a player whose library is empty, any effect or turn-based
        // action that would cause that player to draw a card will cause you to draw a card".
        Scenario::new("Plagiarize replaces a draw from an empty library")
            .at(2, P1, TurnStep::Upkeep)
            // A second copy that could be cast, so that the game stops for each step.
            .battlefield(P0, &[ISLAND; 8])
            .hand(P0, &[PLAGIARIZE, PLAGIARIZE])
            .library(P0, &[Card::Plains; 3])
            .library(P1, &[])
            .actions(&[
                ME.casts(PLAGIARIZE),
                ME.targets_player(THEM),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                ME.has(Zone::Hand, Card::Plains, 1),
                THEM.has_cards(Zone::Hand, 0),
            ]),
    ];
}

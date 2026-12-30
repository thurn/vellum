// Generated from the card store by `just card header`: notes go below the end marker.
//! Aeon Engine {5}
//! Artifact
//!
//! This artifact enters tapped.
//! {T}, Exile this artifact: Reverse the game's turn order. (For example, if play had proceeded
//! clockwise around the table, it now goes counterclockwise.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AeonEngine
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::EXILE]))
            .effect(&reverse_turn_order()),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ENGINE: &str = Card::AeonEngine;
    const ISLAND: &str = Card::Island;
    const BEARS: &str = Prop::Vanilla;

    /// Three players on the turn of the first, whose turns would be followed by the second's.
    const TABLE: Scenario = Scenario::setup()
        .seats(3)
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6])
        .library(P2, &[ISLAND; 6]);

    pub const SCENARIOS: &[Scenario] = &[
        TABLE
            .titled("Aeon Engine makes the third player's turn come before the second's")
            .battlefield(P0, &[ENGINE])
            .actions(&[
                ME.activates(ENGINE, 1),
                ME.has(Zone::Exile, ENGINE, 1),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                Player(P2).has_cards(Zone::Hand, 1),
                THEM.has_cards(Zone::Hand, 0),
                advance_to(3, TurnStep::PrecombatMain),
                THEM.has_cards(Zone::Hand, 1),
                ME.has_cards(Zone::Hand, 0),
                advance_to(4, TurnStep::PrecombatMain),
                ME.has_cards(Zone::Hand, 1),
                Player(P2).has_cards(Zone::Hand, 1),
            ]),
        TABLE
            .titled("Aeon Engine used on another player's turn changes who comes after them")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P2, &[ENGINE])
            .actions(&[
                Player(P2).activates(ENGINE, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.has_cards(Zone::Hand, 1),
                Player(P2).has_cards(Zone::Hand, 0),
            ]),
        // Ruling: a second reversal returns to the default order.
        TABLE
            .titled("Two Aeon Engines leave the turn order as it was")
            .battlefield(P0, &[ENGINE, ENGINE])
            .actions(&[
                ME.activates(ENGINE, 1),
                Resolve,
                ME.activates(ENGINE, 1),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.has_cards(Zone::Hand, 1),
                Player(P2).has_cards(Zone::Hand, 0),
            ]),
        // Ruling: the order of any pending extra turns isn't affected.
        TABLE
            .titled("a waiting extra turn is taken before the reversed order goes on")
            .interaction(&[Card::TimeWarp])
            .hand(P0, &[Card::TimeWarp])
            .battlefield(P0, &[ENGINE, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
            .actions(&[
                ME.casts(Card::TimeWarp),
                ME.targets_player(THEM),
                Resolve,
                ME.activates(ENGINE, 1),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.has_cards(Zone::Hand, 1),
                advance_to(3, TurnStep::PrecombatMain),
                Player(P2).has_cards(Zone::Hand, 1),
                advance_to(4, TurnStep::PrecombatMain),
                THEM.has_cards(Zone::Hand, 2),
            ]),
        // Ruling: reversed during an extra turn, the next turn that isn't extra goes to the next
        // player in turn order from the last player who took one that wasn't.
        TABLE
            .titled("Aeon Engine used in an extra turn counts from the last regular turn")
            .interaction(&[Card::TimeWarp])
            .hand(P0, &[Card::TimeWarp])
            .battlefield(P0, &[ISLAND; 5])
            .battlefield(P1, &[ENGINE])
            .actions(&[
                ME.casts(Card::TimeWarp),
                ME.targets_player(THEM),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.activates(ENGINE, 1),
                Resolve,
                advance_to(3, TurnStep::PrecombatMain),
                Player(P2).has_cards(Zone::Hand, 1),
                THEM.has_cards(Zone::Hand, 1),
            ]),
        // CR 101.4: the choices follow the turn order.
        TABLE
            .titled("players choose in the reversed turn order")
            .interaction(&[Card::InnocentBlood])
            .hand(P0, &[Card::InnocentBlood])
            .battlefield(P0, &[ENGINE, Card::Swamp])
            .battlefield(P1, &[BEARS, Prop::Flier])
            .battlefield(P2, &[BEARS, Prop::Flier])
            .actions(&[
                ME.activates(ENGINE, 1),
                Resolve,
                ME.casts(Card::InnocentBlood),
                Resolve,
                Player(P2).picks(BEARS),
                THEM.picks(Prop::Flier),
                THEM.controls(BEARS, 1),
                Player(P2).controls(Prop::Flier, 1),
            ]),
        // CR 800.4a: the order goes on past a player who has left the game.
        TABLE
            .titled("the reversed turn order skips a player who has left")
            .seats(4)
            .library(P3, &[ISLAND; 6])
            .battlefield(P0, &[ENGINE])
            .actions(&[
                ME.activates(ENGINE, 1),
                Resolve,
                Action::Concede { player: P3 },
                advance_to(2, TurnStep::PrecombatMain),
                Player(P2).has_cards(Zone::Hand, 1),
                advance_to(3, TurnStep::PrecombatMain),
                THEM.has_cards(Zone::Hand, 1),
                ME.has_cards(Zone::Hand, 0),
            ]),
        // Nobody changes seats, so the player to the right is the same one.
        TABLE
            .titled("the player to your right stays the same when the turn order is reversed")
            .interaction(&[Card::HithlainRope])
            .battlefield(P0, &[ENGINE, Card::HithlainRope, ISLAND, ISLAND])
            .actions(&[
                ME.activates(ENGINE, 1),
                Resolve,
                ME.activates(Card::HithlainRope, 2),
                Resolve,
                Player(P2).controls(Card::HithlainRope, 1),
                THEM.controls(Card::HithlainRope, 0),
            ]),
        // Ruling: with two players it has no noticeable effect.
        Scenario::new("Aeon Engine changes nothing for two players")
            .battlefield(P0, &[ENGINE])
            .library(P0, &[ISLAND; 3])
            .library(P1, &[ISLAND; 3])
            .actions(&[
                ME.activates(ENGINE, 1),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.has_cards(Zone::Hand, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.has_cards(Zone::Hand, 1),
            ]),
    ];
}

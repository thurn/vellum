// Generated from the card store by `just card header`: notes go below the end marker.
//! Dakra Mystic {U}
//! Creature — Merfolk Wizard, 1/1
//!
//! {U}, {T}: Each player reveals the top card of their library. You may put the revealed cards into
//! their owners' graveyards. If you don't, each player draws a card.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DakraMystic
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP])).effect(&sequence(&[
            reveal(top_of_library(&Players::EachPlayer, 1)),
            may(you(), &put_into_graveyard(those())),
            if_then(
                Condition::Not(&Condition::Did),
                &draw(Players::EachPlayer, 1),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MYSTIC: &str = Card::DakraMystic;
    const BOARD: &[&str] = &[MYSTIC, Card::Island];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Dakra Mystic puts every revealed card into its owner's graveyard")
            .seats(3)
            .battlefield(P0, BOARD)
            .library(P0, &[Card::Plains, Card::Swamp])
            .library(P1, &[Card::Forest, Card::Swamp])
            .library(P2, &[Card::Mountain, Card::Swamp])
            .actions(&[
                ME.activates(MYSTIC, 0),
                Resolve,
                ME.yes(),
                advance_to(1, TurnStep::PrecombatMain),
                ME.has(Zone::Graveyard, Card::Plains, 1),
                THEM.has(Zone::Graveyard, Card::Forest, 1),
                Player(P2).has(Zone::Graveyard, Card::Mountain, 1),
                ME.has_cards(Zone::Hand, 0),
                THEM.has_cards(Zone::Hand, 0),
                Player(P2).has_cards(Zone::Hand, 0),
            ]),
        Scenario::new("Declining Dakra Mystic has each player draw the revealed card")
            .seats(3)
            .battlefield(P0, BOARD)
            .library(P0, &[Card::Plains, Card::Swamp])
            .library(P1, &[Card::Forest, Card::Swamp])
            .library(P2, &[Card::Mountain, Card::Swamp])
            .actions(&[
                ME.activates(MYSTIC, 0),
                Resolve,
                ME.no(),
                ME.has(Zone::Hand, Card::Plains, 1),
                THEM.has(Zone::Hand, Card::Forest, 1),
                Player(P2).has(Zone::Hand, Card::Mountain, 1),
            ]),
        // The others' cards move, and the player with no library draws nothing and stays in.
        Scenario::new("Dakra Mystic reveals nothing from an empty library")
            .seats(3)
            .battlefield(P0, BOARD)
            .library(P0, &[Card::Plains, Card::Swamp])
            .library(P1, &[])
            .library(P2, &[Card::Mountain, Card::Swamp])
            .actions(&[
                ME.activates(MYSTIC, 0),
                Resolve,
                ME.yes(),
                advance_to(1, TurnStep::PrecombatMain),
                ME.has(Zone::Graveyard, Card::Plains, 1),
                Player(P2).has(Zone::Graveyard, Card::Mountain, 1),
                THEM.has_cards(Zone::Graveyard, 0),
            ]),
        Scenario::new("Dakra Mystic reveals a shared library's one top card")
            .shared()
            .battlefield(P0, BOARD)
            .shared_library(&[Card::Plains, Card::Forest, Card::Swamp])
            .actions(&[
                ME.activates(MYSTIC, 0),
                Resolve,
                ME.yes(),
                advance_to(1, TurnStep::PrecombatMain),
                ME.library_top(&[Card::Forest, Card::Swamp]),
                ME.has_cards(Zone::Hand, 0),
                THEM.has_cards(Zone::Hand, 0),
            ]),
    ];
}

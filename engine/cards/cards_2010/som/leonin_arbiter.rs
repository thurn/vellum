// Generated from the card store by `just card header`: notes go below the end marker.
//! Leonin Arbiter {1}{W}
//! Creature — Cat Cleric, 2/2
//!
//! Players can't search libraries. Any player may pay {2} for that player to ignore this effect
//! until end of turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeoninArbiter
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::SearchLibraries,
            when: When::Never,
        }),
        Ability::pay_to_ignore(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ARBITER: &str = Card::LeoninArbiter;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a tutor finds nothing for the player who controls Leonin Arbiter")
            .interaction(&[Card::DemonicTutor])
            .battlefield(P0, &[ARBITER, Card::Swamp, Card::Swamp])
            .hand(P0, &[Card::DemonicTutor])
            .library(P0, &[Card::Plains, Card::Island])
            .actions(&[
                ME.casts(Card::DemonicTutor),
                Resolve,
                ME.has(Zone::Graveyard, Card::DemonicTutor, 1),
                ME.has_cards(Zone::Hand, 0),
                ME.has_cards(Zone::Library, 2),
            ]),
        // The ruling: a player who paid may search for the rest of the turn.
        Scenario::new("a player pays for an opponent's Leonin Arbiter and then searches")
            .interaction(&[Card::DemonicTutor])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp])
            .battlefield(P1, &[ARBITER])
            .hand(P0, &[Card::DemonicTutor])
            .library(P0, &[Card::Plains, Card::Island])
            .actions(&[
                ME.activates(ARBITER, 1),
                ME.casts(Card::DemonicTutor),
                Resolve,
                ME.picks(Card::Plains),
                ME.has(Zone::Hand, Card::Plains, 1),
                ME.has_cards(Zone::Library, 1),
            ]),
    ];
}

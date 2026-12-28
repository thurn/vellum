// Generated from the card store by `just card header`: notes go below the end marker.
//! Tainted Pact {1}{B}
//! Instant
//!
//! Exile the top card of your library. You may put that card into your hand unless it has the same
//! name as another card exiled this way. Repeat this process until you put a card into your hand or
//! you exile two cards with the same name, whichever comes first.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Two cards exiled this way have a name in common. The process ends with the first such pair, so
/// the later of the two is always the card just exiled.
const SAME_NAME: Condition = Condition::ShareNameAtLeast {
    among: &Objects::ExiledThisWay,
    count: 2,
};

static EXILE_AND_MAY_TAKE: Effect = sequence(&[
    exile(top_of_library(&Players::You, 1)),
    if_then(
        // With an empty library no card was exiled, and there is none to take.
        Condition::All(&[Condition::Did, Condition::Not(&SAME_NAME)]),
        &may(you(), &return_to_hand(those())),
    ),
]);

pub static CARD: CardDef = Printed::TaintedPact
    .abilities(&[Ability::spell().effect(&repeat_while(
        you(),
        &EXILE_AND_MAY_TAKE,
        &Condition::Not(&Condition::Any(&[Condition::Did, SAME_NAME])),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PACT: &str = Card::TaintedPact;
    const MANA: &[&str] = &[Card::Swamp; 2];

    pub const SCENARIOS: &[Scenario] = &[
        // The second Island has the name of the first, so it stays in exile and the process ends.
        Scenario::new("Tainted Pact ends at the second card with one name")
            .battlefield(P0, MANA)
            .hand(P0, &[PACT])
            .library(
                P0,
                &[Card::Island, Card::Plains, Card::Island, Card::Forest],
            )
            .actions(&[
                ME.casts(PACT),
                Resolve,
                ME.no(),
                ME.no(),
                ME.has(Zone::Exile, Card::Island, 2),
                ME.has(Zone::Exile, Card::Plains, 1),
                ME.has_cards(Zone::Hand, 0),
                ME.has_cards(Zone::Library, 1),
            ]),
        Scenario::new("Tainted Pact stops at the card its controller takes")
            .battlefield(P0, MANA)
            .hand(P0, &[PACT])
            .library(P0, &[Card::Island, Card::Plains, Card::Forest])
            .actions(&[
                ME.casts(PACT),
                Resolve,
                ME.no(),
                ME.yes(),
                ME.has(Zone::Exile, Card::Island, 1),
                ME.has(Zone::Hand, Card::Plains, 1),
                ME.has_cards(Zone::Library, 1),
            ]),
        Scenario::new("Tainted Pact ends with the library")
            .battlefield(P0, MANA)
            .hand(P0, &[PACT])
            .library(P0, &[Card::Island])
            .actions(&[
                ME.casts(PACT),
                Resolve,
                ME.no(),
                ME.has(Zone::Exile, Card::Island, 1),
                ME.has_cards(Zone::Library, 0),
                stack(0),
            ]),
    ];
}

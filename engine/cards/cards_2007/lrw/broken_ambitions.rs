// Generated from the card store by `just card header`: notes go below the end marker.
//! Broken Ambitions {X}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {X}. Clash with an opponent. If you win, that
//! spell's controller mills four cards. (Each clashing player reveals the top card of their
//! library, then puts that card on their choice of the top or bottom. A player wins if their card
//! had a greater mana value.)
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrokenAmbitions
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            unless_pays(&counter(target()), its_controller(), mana("{X}")),
            clash_with_an_opponent(),
            if_then(if_you_win_the_clash(), &mill(controller_of(target()), 4)),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AMBITIONS: &str = Card::BrokenAmbitions;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Broken Ambitions counters when X is unpaid and mills on a won clash")
                .battlefield(P0, &[Card::Island, Card::Island, Card::Island])
                .hand(P0, &[AMBITIONS])
                .library(P0, &[Prop::Flier, Card::Island])
                .battlefield(P1, &[Card::Island, Card::Island])
                .hand(P1, &[Prop::Vanilla])
                .library(
                    P1,
                    &[
                        Card::Island,
                        Card::Plains,
                        Card::Swamp,
                        Card::Mountain,
                        Card::Forest,
                    ],
                )
                .actions(&[
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.casts(Prop::Vanilla),
                    ME.casts(AMBITIONS),
                    ME.x(2),
                    THEM.yes(),
                    ME.yes(),
                    THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                    THEM.has_cards(Zone::Graveyard, 5),
                ]),
        ];
}

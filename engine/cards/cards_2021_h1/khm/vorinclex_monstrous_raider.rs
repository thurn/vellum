// Generated from the card store by `just card header`: notes go below the end marker.
//! Vorinclex, Monstrous Raider {4}{G}{G}
//! Legendary Creature — Phyrexian Praetor, 6/6
//!
//! Trample, haste
//! If you would put one or more counters on a permanent or player, put twice that many of each of
//! those kinds of counters on that permanent or player instead.
//! If an opponent would put one or more counters on a permanent or player, they put half that many
//! of each of those kinds of counters on that permanent or player instead, rounded down.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DOUBLED: Replacement =
    Replacement::counters_you_put(&Filter::Any, Players::EachPlayer, Rewrite::Multiply(2));
static HALVED: Replacement = Replacement::counters_put_by(
    Players::EachOpponent,
    &Filter::Any,
    Players::EachPlayer,
    Rewrite::HalveRoundedDown,
);

pub static CARD: CardDef = Printed::VorinclexMonstrousRaider
    .keywords(Keywords::TRAMPLE.union(Keywords::HASTE))
    .abilities(&[Ability::replacing(&DOUBLED), Ability::replacing(&HALVED)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("vorinclex doubles the loyalty a planeswalker enters with")
            .interaction(&["Chandra, Fire Artisan"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    "Vorinclex, Monstrous Raider",
                    "Mountain",
                    "Mountain",
                    "Mountain",
                    "Mountain",
                ],
            )
            .hand(P0, &["Chandra, Fire Artisan"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Chandra, Fire Artisan"),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "Chandra, Fire Artisan",
                    kind: CounterKind::Loyalty,
                    count: 8,
                }),
            ]),
        Scenario::new("vorinclex doubles the poison its controller gives each player")
            .interaction(&["Ichor Rats"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &["Swamp", "Swamp", "Swamp", "Vorinclex, Monstrous Raider"],
            )
            .hand(P0, &["Ichor Rats"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Ichor Rats"),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::PlayerCounters {
                    player: P0,
                    kind: CounterKind::Poison,
                    count: 2,
                }),
                Action::assert(Assertion::PlayerCounters {
                    player: P1,
                    kind: CounterKind::Poison,
                    count: 2,
                }),
            ]),
        Scenario::new("vorinclex doubles the counters dragonscale boon puts")
            .interaction(&["Dragonscale Boon"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    "Forest",
                    "Forest",
                    "Forest",
                    "Forest",
                    "Vorinclex, Monstrous Raider",
                    "Grizzly Bears",
                ],
            )
            .hand(P0, &["Dragonscale Boon"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Dragonscale Boon"),
                Action::choose(P0, DecisionKind::Target, "Grizzly Bears"),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "Grizzly Bears",
                    kind: CounterKind::PlusOne,
                    count: 4,
                }),
            ]),
    ];
}

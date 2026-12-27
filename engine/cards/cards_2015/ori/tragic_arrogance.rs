// Generated from the card store by `just card header`: notes go below the end marker.
//! Tragic Arrogance {3}{W}{W}
//! Sorcery
//!
//! For each player, you choose from among the permanents that player controls an artifact, a
//! creature, an enchantment, and a planeswalker. Then each player sacrifices all other nonland
//! permanents they control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TragicArrogance
    .abilities(&[Ability::spell().effect(&choose_by_type_sacrifice_rest(
        Players::EachPlayer,
        Filter::Any,
        nonland(),
        &[
            Types::ARTIFACT,
            Types::CREATURE,
            Types::ENCHANTMENT,
            Types::PLANESWALKER,
        ],
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("You choose for three players, and unchosen lands survive")
            .seats(3)
            .hand(P0, &[Card::TragicArrogance])
            .interaction(&[Card::DarksteelCitadel, Card::SolRing])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Ornithopter,
                    Card::GrizzlyBears,
                ],
            )
            .battlefield(P1, &[Card::DarksteelCitadel, Card::SolRing, Card::Island])
            .battlefield(P2, &[Card::GrizzlyBears, Card::HillGiant, Card::Forest])
            .actions(&[
                ME.casts(Card::TragicArrogance),
                Resolve,
                ME.picks(Card::Ornithopter),
                ME.picks(Card::DarksteelCitadel),
                ME.picks(Card::HillGiant),
                ME.controls(Card::Ornithopter, 1),
                ME.controls(Card::GrizzlyBears, 0),
                ME.controls(Card::Plains, 5),
                THEM.controls(Card::DarksteelCitadel, 1),
                THEM.controls(Card::SolRing, 0),
                THEM.controls(Card::Island, 1),
                Player(P2).controls(Card::HillGiant, 1),
                Player(P2).controls(Card::GrizzlyBears, 0),
                Player(P2).controls(Card::Forest, 1),
            ]),
        Scenario::new("An unchosen stolen artifact goes to its owner's graveyard")
            .hand(P0, &[Card::ActOfTreason, Card::TragicArrogance])
            .interaction(&[Card::ActOfTreason, Card::SolRing])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::SolRing,
                    Card::GrizzlyBears,
                ],
            )
            .battlefield(P1, &[Card::Ornithopter])
            .actions(&[
                ME.casts(Card::ActOfTreason),
                ME.targets(Card::Ornithopter),
                Resolve,
                ME.casts(Card::TragicArrogance),
                Resolve,
                ME.picks(Card::SolRing),
                ME.picks(Card::GrizzlyBears),
                ME.controls(Card::Ornithopter, 0),
                THEM.has(Zone::Graveyard, Card::Ornithopter, 1),
                ME.controls(Card::SolRing, 1),
            ]),
        Scenario::new("Only the chosen token of two alike survives")
            .hand(P0, &[Card::RaiseTheAlarm, Card::TragicArrogance])
            .interaction(&[Card::RaiseTheAlarm, "Soldier Token"])
            .battlefield(P0, &[Card::Plains; 7])
            .actions(&[
                ME.casts(Card::RaiseTheAlarm),
                Resolve,
                ME.casts(Card::TragicArrogance),
                Resolve,
                ME.controls("Soldier Token", 1),
            ]),
    ];
}

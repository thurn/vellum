// Generated from the card store by `just card header`: notes go below the end marker.
//! Lord Xander, the Collector {4}{U}{B}{R}
//! Legendary Creature — Vampire Demon Noble, 6/6
//!
//! When Lord Xander enters, target opponent discards half the cards in their hand, rounded down.
//! Whenever Lord Xander attacks, defending player mills half their library, rounded down.
//! When Lord Xander dies, target opponent sacrifices half the nonland permanents they control of
//! their choice, rounded down.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OPPONENT: Players = target_player();

pub static CARD: CardDef = Printed::LordXanderTheCollector
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&Effect::Discard {
                player: OPPONENT,
                count: Amount::Half {
                    of: &Amount::Count(&hand_of(&OPPONENT)),
                    round_up: false,
                },
            }),
        whenever_attacks(&for_each_player(
            Players::DefendingPlayer,
            &Effect::Mill {
                player: that_player(),
                count: Amount::Half {
                    of: &Amount::Count(&library_of(&Players::ThatPlayer)),
                    round_up: false,
                },
            },
        )),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::opponent())
            .effect(&sacrifice_half(
                OPPONENT,
                nonland(),
                &Amount::Count(&permanents_controlled_by(&OPPONENT, nonland())),
                false,
            )),
    ])
    .card();

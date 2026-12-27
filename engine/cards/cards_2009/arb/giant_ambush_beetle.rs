// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant Ambush Beetle {3}{B/G}{R}
//! Creature — Insect, 4/3
//!
//! Haste
//! When this creature enters, you may have target creature block it this turn if able.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiantAmbushBeetle
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&may(
            you(),
            &change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BlocksIfAble {
                        blockers: target(),
                        attackers: this(),
                    },
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Markov Warlord {5}{R}
//! Creature — Vampire Warrior, 4/4
//!
//! Haste (This creature can attack and {T} as soon as it comes under your control.)
//! When this creature enters, up to two target creatures can't block this turn.
// End of the generated card header.
// Provisional (unread 32b0dcc87198, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarkovWarlord
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::Block(target()),
                when: When::Never,
            },
            Duration::EndOfTurn,
        ))])
    .card();

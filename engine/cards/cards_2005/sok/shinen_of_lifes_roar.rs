// Generated from the card store by `just card header`: notes go below the end marker.
//! Shinen of Life's Roar {1}{G}
//! Creature — Spirit, 1/2
//!
//! All creatures able to block this creature do so.
//! Channel — {2}{G}{G}, Discard this card: All creatures able to block target creature this turn do
//! so.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LURES: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::MustBlock(target()),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::ShinenOfLifesRoar
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustBlock(Objects::This),
            when: When::AsUsual,
        }),
        Ability::channel(mana("{2}{G}{G}"))
            .target(&TargetSpec::creature())
            .effect(&change_rule(&LURES, Duration::EndOfTurn)),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! The Master, Multiplied {4}{B}{R}
//! Legendary Creature — Time Lord Rogue, 4/3
//!
//! Myriad
//! The "legend rule" doesn't apply to creature tokens you control.
//! Triggered abilities you control can't cause you to sacrifice or exile creature tokens you
//! control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Creature tokens you control".
const YOUR_CREATURE_TOKENS: Filter = Filter::All(&[Filter::Token, creature(), yours()]);

pub static CARD: CardDef = Printed::TheMasterMultiplied
    .abilities(&[
        Ability::myriad(),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::LegendRule(permanents(YOUR_CREATURE_TOKENS)),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ProtectTokensFromOwnTriggers,
            when: When::AsUsual,
        }),
    ])
    .card();

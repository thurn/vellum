// Generated from the card store by `just card header`: notes go below the end marker.
//! Imperial Mask {4}{W}
//! Enchantment
//!
//! When this enchantment enters, if it's not a token, each of your teammates creates a token that's
//! a copy of this enchantment.
//! You have hexproof. (You can't be the target of spells or abilities your opponents control.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImperialMask
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Not(&Condition::Token(this())))
            .effect(&create_copy(Players::EACH_TEAMMATE, this())),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::HEXPROOF),
            when: When::AsUsual,
        }),
    ])
    .card();

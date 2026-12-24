// Generated from the card store by `just card header`: notes go below the end marker.
//! Malicious Intent {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "{T}: Target creature can't block this turn."
// End of the generated card header.
// Provisional (unread c44247627a35, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaliciousIntent
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::Block(target()),
                when: When::Never,
            },
            Duration::EndOfTurn,
        ))])
    .card();

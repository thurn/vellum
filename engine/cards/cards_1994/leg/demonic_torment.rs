// Generated from the card store by `just card header`: notes go below the end marker.
//! Demonic Torment {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack.
//! Prevent all combat damage that would be dealt by enchanted creature.
// End of the generated card header.
// Provisional (unread 7c8aef0180ab, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::DemonicTorment
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack {
                attackers: Objects::AttachedTo,
                unless_defender_controls: None,
            },
            when: When::Never,
        }),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                source: Filter::OneOf(&Objects::AttachedTo),
                combat: Some(true),
                ..DamageMatch::ANY
            }),
            rewrite: Rewrite::PreventAll,
        }),
    ])
    .card();

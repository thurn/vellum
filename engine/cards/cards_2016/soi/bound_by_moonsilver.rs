// Generated from the card store by `just card header`: notes go below the end marker.
//! Bound by Moonsilver {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack, block, or transform.
//! Sacrifice another permanent: Attach this Aura to target creature. Activate only as a sorcery and
//! only once each turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoundByMoonsilver
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::rule_change(&ATTACHED_CANT_TRANSFORM).in_paragraph_before(),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_another(Filter::Any)]))
            .once_each_turn()
            .as_a_sorcery()
            .target(&TargetSpec::creature())
            .effect(&attach(this(), target())),
    ])
    .card();

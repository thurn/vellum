// Generated from the card store by `just card header`: notes go below the end marker.
//! Bind the Monster {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, tap enchanted creature. It deals damage to you equal to its power.
//! Enchanted creature doesn't untap during its controller's untap step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BindTheMonster
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&sequence(&[
            Effect::Tap(Objects::AttachedTo),
            damage_from(
                Objects::AttachedTo,
                &Recipients::Players(Players::You),
                Amount::Power(Objects::AttachedTo),
            ),
        ])),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .card();

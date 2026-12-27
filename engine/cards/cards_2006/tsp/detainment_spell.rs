// Generated from the card store by `just card header`: notes go below the end marker.
//! Detainment Spell {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature's activated abilities can't be activated.
//! {1}{W}: Attach this Aura to target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DetainmentSpell
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ActivateAbilities {
                sources: AbilitySources::AttachedTo,
                mana_abilities: true,
            },
            when: When::Never,
        }),
        Ability::activated(Cost::mana(mana("{1}{W}")))
            .target(&TargetSpec::creature())
            .effect(&attach(this(), target())),
    ])
    .card();

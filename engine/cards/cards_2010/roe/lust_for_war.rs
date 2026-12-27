// Generated from the card store by `just card header`: notes go below the end marker.
//! Lust for War {2}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature becomes tapped, this Aura deals 3 damage to that creature's
//! controller.
//! Enchanted creature attacks each combat if able.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LustForWar
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&const { Trigger::becomes_tapped(vellum_card::Subject::AttachedTo) })
            .effect(&deal_damage_to(controller_of(that_card()), 3)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::AttachedTo),
            when: When::AsUsual,
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(2, Reference::That(ReferenceNoun::Creature))])])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Krasis Incubation {2}{G}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack or block, and its activated abilities can't be activated.
//! {1}{G}{U}, Return this Aura to its owner's hand: Put two +1/+1 counters on enchanted creature.
// End of the generated card header.
// Provisional (unread c934a1522744, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrasisIncubation
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ActivateAbilities {
                sources: AbilitySources::AttachedTo,
                mana_abilities: true,
            },
            when: When::Never,
        })
        .in_paragraph_before(),
        Ability::activated(Cost::of(mana("{1}{G}{U}"), &[CostPart::RETURN_THIS]))
            .effect(&add_counters(Objects::AttachedTo, CounterKind::PlusOne, 2)),
    ])
    .wordings(&[
        Wording::of(1).refers(&[(1, Reference::It)]),
        Wording::of(3).refers(&[(1, Reference::It)]),
    ])
    .card();
